use super::sink::Sink;
use super::*;
use std::{mem, ptr};

struct Apartment;

impl Apartment {
    fn new() -> Result<Self> {
        check(unsafe { OleInitialize(ptr::null_mut()) }, "OleInitialize")?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { OleUninitialize() };
    }
}

struct HostWindow(Handle);

impl Drop for HostWindow {
    fn drop(&mut self) {
        unsafe { win::DestroyWindow(self.0) };
    }
}

pub(crate) struct Client {
    dispatch: Com,
    keyboard: Com,
    host: HostWindow,
    _apartment: Apartment,
}

pub(crate) fn desktop_size(width: i32, height: i32) -> (i32, i32) {
    // RDP display control accepts 200–8192 pixels per dimension and even widths.
    (width.clamp(200, 8192) & !1, height.clamp(200, 8192))
}

impl Client {
    pub(crate) fn new(parent: Handle, generation: usize) -> Result<Self> {
        let apartment = Apartment::new()?;
        // ATL registers process-wide classes and subclasses the host window.
        static ATL: std::sync::OnceLock<Handle> = std::sync::OnceLock::new();
        let atl = *ATL.get_or_init(|| unsafe {
            win::LoadLibraryExW(win::wide("atl.dll").as_ptr(), 0, 0x800)
        });
        win::require(atl != 0, "atl.dll")?;
        let symbol = unsafe { GetProcAddress(atl, c"AtlAxCreateControlEx".as_ptr().cast()) };
        win::require(!symbol.is_null(), "AtlAxCreateControlEx")?;
        let create: CreateControl = unsafe { mem::transmute(symbol) };
        let host = HostWindow(super::super::create(parent, "STATIC", "", 0x46010000, 0)?);
        let sink = Sink::create(parent, generation);
        let mut control = ptr::null_mut();
        check(
            unsafe {
                create(
                    win::wide(CLIENT).as_ptr(),
                    host.0,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    &mut control,
                    &EVENTS,
                    sink.0,
                )
            },
            "AtlAxCreateControlEx",
        )?;
        let control = Com::from_raw(control, "MsRdpClient9")?;
        Ok(Self {
            dispatch: control.query(&DISPATCH, "IDispatch")?,
            keyboard: control.query(&NON_SCRIPTABLE, "IMsRdpClientNonScriptable")?,
            host,
            _apartment: apartment,
        })
    }

    pub(crate) fn window(&self) -> Handle {
        self.host.0
    }

    fn advanced_settings(&self) -> Result<Com> {
        self.dispatch
            .invoke("AdvancedSettings8", GET, &mut [])?
            .into_dispatch("AdvancedSettings8")
    }

    pub(crate) fn configure(
        &self,
        host: &str,
        port: u16,
        user: &str,
        smart_size: bool,
        size: (i32, i32),
    ) -> Result<()> {
        self.dispatch.put("Server", Variant::string(host)?)?;
        self.dispatch.put("UserName", Variant::string(user)?)?;
        let (width, height) = desktop_size(size.0, size.1);
        self.dispatch.put("DesktopWidth", Variant::integer(width))?;
        self.dispatch
            .put("DesktopHeight", Variant::integer(height))?;
        let advanced = self.advanced_settings()?;
        for (name, value) in [
            ("RDPPort", Variant::integer(i32::from(port))),
            ("SmartSizing", Variant::boolean(smart_size)),
            ("EnableCredSspSupport", Variant::boolean(true)),
            ("AuthenticationLevel", Variant::value(VT_UI4, 2)),
            ("RedirectClipboard", Variant::boolean(false)),
            ("RedirectDrives", Variant::boolean(false)),
            ("RedirectPrinters", Variant::boolean(false)),
            ("DisplayConnectionBar", Variant::boolean(true)),
            ("ConnectionBarShowRestoreButton", Variant::boolean(true)),
        ] {
            advanced.put(name, value)?;
        }
        let options = self
            .dispatch
            .query(&NON_SCRIPTABLE4, "IMsRdpClientNonScriptable4")?;
        // Slots are from mstscax's type library and include inherited methods.
        for (slot, value, name) in [
            (19, -1, "PromptForCredentials"),
            (45, 0, "AllowCredentialSaving"),
            (47, -1, "PromptForCredsOnClient"),
        ] {
            let set: unsafe extern "system" fn(ComPtr, i16) -> HResult =
                unsafe { mem::transmute(options.slot(slot)) };
            check(unsafe { set(options.0, value) }, name)?;
        }
        // FullScreen requires the native connection bar text to be set first.
        let bar_text = Variant::string(host)?;
        let set_bar_text: unsafe extern "system" fn(ComPtr, *const u16) -> HResult =
            unsafe { mem::transmute(options.slot(35)) };
        check(
            unsafe { set_bar_text(options.0, bar_text.data[0] as *const u16) },
            "ConnectionBarText",
        )?;
        Ok(())
    }

    pub(crate) fn set_fullscreen(&self, enabled: bool) -> Result<()> {
        self.dispatch.put("FullScreen", Variant::boolean(enabled))
    }

    #[cfg(test)]
    pub(crate) fn fullscreen_is_configured(&self) -> Result<bool> {
        let advanced = self.advanced_settings()?;
        let connection_bar = advanced.invoke("DisplayConnectionBar", GET, &mut [])?;
        let restore = advanced.invoke("ConnectionBarShowRestoreButton", GET, &mut [])?;
        Ok(self.dispatch.member_id("FullScreen").is_ok()
            && [connection_bar, restore]
                .iter()
                .all(|value| value.kind == VT_BOOL && value.data[0] as u16 != 0))
    }

    pub(crate) fn set_smart_sizing(&self, enabled: bool) -> Result<()> {
        self.advanced_settings()?
            .put("SmartSizing", Variant::boolean(enabled))
    }

    pub(crate) fn resize_desktop(&self, (width, height): (i32, i32)) -> Result<()> {
        // Automation takes arguments in reverse order. Leave physical size and DPI unspecified.
        let mut args =
            [0, 0, 0, 0, 0, height, width].map(|value| Variant::value(VT_UI4, value as usize));
        self.dispatch
            .invoke("UpdateSessionDisplaySettings", METHOD, &mut args)
            .map(drop)
    }

    #[cfg(test)]
    pub(crate) fn display_resize_is_available(&self) -> bool {
        self.dispatch
            .member_id("UpdateSessionDisplaySettings")
            .is_ok()
    }

    #[cfg(test)]
    pub(crate) fn smart_sizing(&self) -> Result<bool> {
        self.advanced_settings()?
            .invoke("SmartSizing", GET, &mut [])
            .map(|value| value.kind == VT_BOOL && value.data[0] as u16 != 0)
    }

    pub(crate) fn connect(&self) -> Result<()> {
        self.dispatch.invoke("Connect", METHOD, &mut []).map(drop)
    }

    pub(crate) fn disconnect(&self) {
        let _ = self.dispatch.invoke("Disconnect", METHOD, &mut []);
    }

    pub(crate) fn send_keys(&self, releases: &mut [i16], keys: &mut [i32]) -> Result<()> {
        // IUnknown (3), IMsTscNonScriptable (10), NotifyRedirectDeviceChange (1).
        let send: unsafe extern "system" fn(ComPtr, i32, *mut i16, *mut i32) -> HResult =
            unsafe { mem::transmute(self.keyboard.slot(14)) };
        check(
            unsafe {
                send(
                    self.keyboard.0,
                    keys.len() as i32,
                    releases.as_mut_ptr(),
                    keys.as_mut_ptr(),
                )
            },
            "SendKeys",
        )
    }

    pub(crate) fn disconnect_message(&self, code: u32) -> Option<String> {
        let extended = self
            .dispatch
            .invoke("ExtendedDisconnectReason", GET, &mut [])
            .ok()?;
        let text = self
            .dispatch
            .invoke(
                "GetErrorDescription",
                METHOD,
                &mut [
                    Variant::value(VT_UI4, extended.data[0] as u32 as usize),
                    Variant::value(VT_UI4, code as usize),
                ],
            )
            .ok()?;
        let raw = text.data[0] as *const u16;
        if text.kind != VT_BSTR || raw.is_null() {
            return None;
        }
        let units = unsafe { std::slice::from_raw_parts(raw, SysStringLen(raw) as usize) };
        let message = String::from_utf16_lossy(units);
        let trimmed = message.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }
}
