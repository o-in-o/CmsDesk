use crate::{
    language::Result,
    win::{self, Handle},
};
use std::{
    ffi::c_void,
    mem, ptr,
    sync::atomic::{AtomicU32, Ordering},
};

type ComPtr = *mut c_void;
type HResult = i32;
type QueryInterface = unsafe extern "system" fn(ComPtr, &Guid, *mut ComPtr) -> HResult;
type Reference = unsafe extern "system" fn(ComPtr) -> u32;
type GetIds =
    unsafe extern "system" fn(ComPtr, &Guid, *const *const u16, u32, u32, *mut i32) -> HResult;
type Invoke = unsafe extern "system" fn(
    ComPtr,
    i32,
    &Guid,
    u32,
    u16,
    &mut Params,
    *mut Variant,
    *mut Exception,
    *mut u32,
) -> HResult;
type CreateControl = unsafe extern "system" fn(
    *const u16,
    Handle,
    ComPtr,
    *mut ComPtr,
    *mut ComPtr,
    &Guid,
    ComPtr,
) -> HResult;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Guid(u32, u16, u16, [u8; 8]);

const NULL: Guid = Guid(0, 0, 0, [0; 8]);
const UNKNOWN: Guid = Guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const DISPATCH: Guid = Guid(0x00020400, 0, 0, UNKNOWN.3);
const EVENTS: Guid = Guid(
    0x336d5562,
    0xefa8,
    0x482e,
    [0x8c, 0xb3, 0xc5, 0xc0, 0xfc, 0x7a, 0x7d, 0xb6],
);
const NON_SCRIPTABLE: Guid = Guid(
    0x2f079c4c,
    0x87b2,
    0x4afd,
    [0x97, 0xab, 0x20, 0xcd, 0xb4, 0x30, 0x38, 0xae],
);
const NON_SCRIPTABLE4: Guid = Guid(
    0xf50fa8aa,
    0x1c7d,
    0x4f59,
    [0xb1, 0x5c, 0xa9, 0x0c, 0xac, 0xae, 0x1f, 0xcb],
);
const CLIENT: &str = "{A3BC03A0-041D-42E3-AD22-882B7865C9C5}";
const E_NOINTERFACE: i32 = 0x80004002u32 as i32;
const E_NOTIMPL: i32 = 0x80004001u32 as i32;
const DISP_E_EXCEPTION: i32 = 0x80020009u32 as i32;
const METHOD: u16 = 1;
const GET: u16 = 2;
const PUT: u16 = 4;
const VT_I4: u16 = 3;
const VT_BSTR: u16 = 8;
const VT_DISPATCH: u16 = 9;
const VT_BOOL: u16 = 11;
const VT_UI4: u16 = 19;

pub(super) const WM_EVENT: u32 = 0x8060;
pub(super) const LOGIN_COMPLETE: i32 = 3;
pub(super) const DISCONNECTED: i32 = 4;
pub(super) const ENTER_FULLSCREEN: i32 = 5;
pub(super) const LEAVE_FULLSCREEN: i32 = 6;
pub(super) const FATAL_ERROR: i32 = 10;

#[link(name = "ole32")]
unsafe extern "system" {
    fn OleInitialize(reserved: ComPtr) -> HResult;
    fn OleUninitialize();
}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SysAllocStringLen(data: *const u16, length: u32) -> *mut u16;
    fn SysFreeString(data: *mut u16);
    fn SysStringLen(data: *const u16) -> u32;
    fn VariantClear(value: *mut Variant) -> HResult;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
}

#[repr(C)]
struct Variant {
    kind: u16,
    reserved: [u16; 3],
    data: [usize; 2],
}

impl Variant {
    fn empty() -> Self {
        Self::value(0, 0)
    }

    fn value(kind: u16, data: usize) -> Self {
        Self {
            kind,
            reserved: [0; 3],
            data: [data, 0],
        }
    }

    fn integer(value: i32) -> Self {
        Self::value(VT_I4, value as u32 as usize)
    }

    fn boolean(value: bool) -> Self {
        Self::value(VT_BOOL, if value { 0xffff } else { 0 })
    }

    fn string(text: &str) -> Result<Self> {
        let wide: Vec<_> = text.encode_utf16().collect();
        let string = unsafe { SysAllocStringLen(wide.as_ptr(), wide.len() as u32) };
        if string.is_null() {
            return Err("SysAllocStringLen".into());
        }
        Ok(Self::value(VT_BSTR, string as usize))
    }

    fn into_dispatch(mut self, operation: &str) -> Result<Com> {
        if self.kind != VT_DISPATCH {
            return Err(operation.into());
        }
        let raw = self.data[0] as ComPtr;
        self.kind = 0;
        Com::from_raw(raw, operation)
    }
}

impl Drop for Variant {
    fn drop(&mut self) {
        unsafe { VariantClear(self) };
    }
}

#[repr(C)]
struct Params {
    args: *mut Variant,
    named: *mut i32,
    count: u32,
    named_count: u32,
}

#[repr(C)]
#[derive(Default)]
struct Exception {
    code: u16,
    reserved: u16,
    source: *mut u16,
    description: *mut u16,
    help_file: *mut u16,
    help_context: u32,
    pointer: ComPtr,
    fill: Option<unsafe extern "system" fn(*mut Exception) -> HResult>,
    status: HResult,
}

impl Drop for Exception {
    fn drop(&mut self) {
        unsafe {
            SysFreeString(self.source);
            SysFreeString(self.description);
            SysFreeString(self.help_file);
        }
    }
}

fn check(status: HResult, operation: &str) -> Result<()> {
    if status < 0 {
        Err(format!("{operation} (0x{:08X})", status as u32))
    } else {
        Ok(())
    }
}

struct Com(ComPtr);

impl Com {
    fn from_raw(raw: ComPtr, operation: &str) -> Result<Self> {
        if raw.is_null() {
            Err(operation.into())
        } else {
            Ok(Self(raw))
        }
    }

    // All interfaces used here are in-process COM interfaces from the Windows type library.
    fn slot(&self, index: usize) -> *const c_void {
        unsafe { *(*(self.0 as *const *const *const c_void)).add(index) }
    }

    fn query(&self, iid: &Guid, operation: &str) -> Result<Self> {
        let method: QueryInterface = unsafe { mem::transmute(self.slot(0)) };
        let mut result = ptr::null_mut();
        check(unsafe { method(self.0, iid, &mut result) }, operation)?;
        Self::from_raw(result, operation)
    }

    fn member_id(&self, name: &str) -> Result<i32> {
        let utf16 = win::wide(name);
        let get_ids: GetIds = unsafe { mem::transmute(self.slot(5)) };
        let mut id = 0;
        check(
            unsafe { get_ids(self.0, &NULL, &utf16.as_ptr(), 1, 0x0400, &mut id) },
            name,
        )?;
        Ok(id)
    }

    fn invoke(&self, name: &str, flags: u16, args: &mut [Variant]) -> Result<Variant> {
        let id = self.member_id(name)?;
        let invoke: Invoke = unsafe { mem::transmute(self.slot(6)) };
        let mut put_id = -3; // DISPID_PROPERTYPUT
        let mut params = Params {
            args: if args.is_empty() {
                ptr::null_mut()
            } else {
                args.as_mut_ptr()
            },
            named: if flags == PUT {
                &mut put_id
            } else {
                ptr::null_mut()
            },
            count: args.len() as u32,
            named_count: u32::from(flags == PUT),
        };
        let mut result = Variant::empty();
        let mut exception = Exception::default();
        let status = unsafe {
            invoke(
                self.0,
                id,
                &NULL,
                0x0400,
                flags,
                &mut params,
                &mut result,
                &mut exception,
                ptr::null_mut(),
            )
        };
        if status == DISP_E_EXCEPTION {
            if let Some(fill) = exception.fill {
                unsafe { fill(&mut exception) };
            }
            if exception.status < 0 {
                check(exception.status, name)?;
            }
        }
        check(status, name)?;
        Ok(result)
    }

    fn put(&self, name: &str, value: Variant) -> Result<()> {
        self.invoke(name, PUT, &mut [value]).map(drop)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        let release: Reference = unsafe { mem::transmute(self.slot(2)) };
        unsafe { release(self.0) };
    }
}

#[repr(C)]
struct SinkVtable {
    query: QueryInterface,
    add_ref: Reference,
    release: Reference,
    type_count: unsafe extern "system" fn(ComPtr, *mut u32) -> HResult,
    type_info: unsafe extern "system" fn(ComPtr, u32, u32, *mut ComPtr) -> HResult,
    ids: GetIds,
    invoke: Invoke,
}

#[repr(C)]
struct Sink {
    vtable: &'static SinkVtable,
    refs: AtomicU32,
    window: Handle,
    generation: usize,
}

impl Sink {
    fn create(window: Handle, generation: usize) -> Com {
        Com(Box::into_raw(Box::new(Self {
            vtable: &SINK_VTABLE,
            refs: AtomicU32::new(1),
            window,
            generation,
        }))
        .cast())
    }
}

static SINK_VTABLE: SinkVtable = SinkVtable {
    query: sink_query,
    add_ref: sink_add_ref,
    release: sink_release,
    type_count: sink_type_count,
    type_info: sink_type_info,
    ids: sink_ids,
    invoke: sink_invoke,
};

unsafe extern "system" fn sink_query(this: ComPtr, iid: &Guid, out: *mut ComPtr) -> HResult {
    unsafe { *out = ptr::null_mut() };
    if ![UNKNOWN, DISPATCH, EVENTS].contains(iid) {
        return E_NOINTERFACE;
    }
    unsafe {
        *out = this;
        sink_add_ref(this);
    }
    0
}

unsafe extern "system" fn sink_add_ref(this: ComPtr) -> u32 {
    unsafe { &*this.cast::<Sink>() }
        .refs
        .fetch_add(1, Ordering::Relaxed)
        + 1
}

unsafe extern "system" fn sink_release(this: ComPtr) -> u32 {
    let remaining = unsafe { &*this.cast::<Sink>() }
        .refs
        .fetch_sub(1, Ordering::AcqRel)
        - 1;
    if remaining == 0 {
        drop(unsafe { Box::from_raw(this.cast::<Sink>()) });
    }
    remaining
}

unsafe extern "system" fn sink_type_count(_: ComPtr, count: *mut u32) -> HResult {
    unsafe { *count = 0 };
    0
}

unsafe extern "system" fn sink_type_info(_: ComPtr, _: u32, _: u32, _: *mut ComPtr) -> HResult {
    E_NOTIMPL
}
unsafe extern "system" fn sink_ids(
    _: ComPtr,
    _: &Guid,
    _: *const *const u16,
    _: u32,
    _: u32,
    _: *mut i32,
) -> HResult {
    E_NOTIMPL
}

unsafe extern "system" fn sink_invoke(
    this: ComPtr,
    event: i32,
    _: &Guid,
    _: u32,
    _: u16,
    params: &mut Params,
    _: *mut Variant,
    _: *mut Exception,
    _: *mut u32,
) -> HResult {
    if matches!(
        event,
        LOGIN_COMPLETE | DISCONNECTED | ENTER_FULLSCREEN | LEAVE_FULLSCREEN | FATAL_ERROR
    ) {
        let sink = unsafe { &*this.cast::<Sink>() };
        let code = if params.count > 0 && !params.args.is_null() {
            let value = unsafe { &*params.args };
            if value.kind == VT_I4 {
                value.data[0] as u32
            } else {
                0
            }
        } else {
            0
        };
        // Leave COM before the panel updates controls or closes the session.
        let packet = ((event as u64) << 32) | u64::from(code);
        unsafe { win::PostMessageW(sink.window, WM_EVENT, sink.generation, packet as isize) };
    }
    0
}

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

pub(super) struct Client {
    dispatch: Com,
    keyboard: Com,
    host: HostWindow,
    _apartment: Apartment,
}

pub(super) fn desktop_size(width: i32, height: i32) -> (i32, i32) {
    // RDP display control accepts 200–8192 pixels per dimension and even widths.
    (width.clamp(200, 8192) & !1, height.clamp(200, 8192))
}

impl Client {
    pub(super) fn new(parent: Handle, generation: usize) -> Result<Self> {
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

    pub(super) fn window(&self) -> Handle {
        self.host.0
    }

    fn advanced_settings(&self) -> Result<Com> {
        self.dispatch
            .invoke("AdvancedSettings8", GET, &mut [])?
            .into_dispatch("AdvancedSettings8")
    }

    pub(super) fn configure(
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

    pub(super) fn set_fullscreen(&self, enabled: bool) -> Result<()> {
        self.dispatch.put("FullScreen", Variant::boolean(enabled))
    }

    #[cfg(test)]
    pub(super) fn fullscreen_is_configured(&self) -> Result<bool> {
        let advanced = self.advanced_settings()?;
        let connection_bar = advanced.invoke("DisplayConnectionBar", GET, &mut [])?;
        let restore = advanced.invoke("ConnectionBarShowRestoreButton", GET, &mut [])?;
        Ok(self.dispatch.member_id("FullScreen").is_ok()
            && [connection_bar, restore]
                .iter()
                .all(|value| value.kind == VT_BOOL && value.data[0] as u16 != 0))
    }

    pub(super) fn set_smart_sizing(&self, enabled: bool) -> Result<()> {
        self.advanced_settings()?
            .put("SmartSizing", Variant::boolean(enabled))
    }

    pub(super) fn resize_desktop(&self, (width, height): (i32, i32)) -> Result<()> {
        // Automation takes arguments in reverse order. Leave physical size and DPI unspecified.
        let mut args =
            [0, 0, 0, 0, 0, height, width].map(|value| Variant::value(VT_UI4, value as usize));
        self.dispatch
            .invoke("UpdateSessionDisplaySettings", METHOD, &mut args)
            .map(drop)
    }

    #[cfg(test)]
    pub(super) fn display_resize_is_available(&self) -> bool {
        self.dispatch
            .member_id("UpdateSessionDisplaySettings")
            .is_ok()
    }

    #[cfg(test)]
    pub(super) fn smart_sizing(&self) -> Result<bool> {
        self.advanced_settings()?
            .invoke("SmartSizing", GET, &mut [])
            .map(|value| value.kind == VT_BOOL && value.data[0] as u16 != 0)
    }

    pub(super) fn connect(&self) -> Result<()> {
        self.dispatch.invoke("Connect", METHOD, &mut []).map(drop)
    }

    pub(super) fn disconnect(&self) {
        let _ = self.dispatch.invoke("Disconnect", METHOD, &mut []);
    }

    pub(super) fn send_keys(&self, releases: &mut [i16], keys: &mut [i32]) -> Result<()> {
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

    pub(super) fn disconnect_message(&self, code: u32) -> Option<String> {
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
