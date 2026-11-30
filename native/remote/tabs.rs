use super::{
    GWLP_USERDATA, SetWindowLongPtrW, TITLE, embedded, focus, frame_size_message, localize_panel,
    reset_modifiers, set_detached,
};
use crate::{
    gui::{
        WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPED, WS_TABSTOP, WS_VISIBLE, create, position,
        register, send, set_text,
        theme::{self, TabItem},
        top_window,
    },
    language::Result,
    localization::Translation,
    win::{self, Handle},
};

const TCM_GETCURSEL: u32 = 0x130b;
const TCM_SETCURSEL: u32 = 0x130c;
const TCM_SETITEMW: u32 = 0x133d;
const TCM_INSERTITEMW: u32 = 0x133e;
const TCN_SELCHANGE: i32 = -551;
const EDITOR: Translation = Translation::new("Editor", "Редактор", "Editor", "编辑器", "एडिटर");
const FLOATING_CLASS: &str = "CmsDeskRemoteWindow";
pub(in crate::gui) const MOVE_PANEL: u32 = 0x8061;

#[repr(C)]
struct CommonControls {
    size: u32,
    classes: u32,
}

#[repr(C)]
struct Notification {
    from: Handle,
    id: usize,
    code: i32,
}

fn tab_label(handle: Handle, message: u32, index: usize, label: Translation) -> isize {
    let mut label = win::wide(label.get());
    let item = TabItem {
        mask: 1,
        text: label.as_mut_ptr(),
        ..TabItem::default()
    };
    send(handle, message, index, &item as *const _ as isize)
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(init: &CommonControls) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindow(hwnd: Handle, command: u32) -> Handle;
    fn GetWindowLongPtrW(hwnd: Handle, index: i32) -> isize;
    fn SetParent(child: Handle, parent: Handle) -> Handle;
}

pub(in crate::gui) struct Tabs {
    handle: Handle,
    panel: Handle,
    floating: Handle,
    active: bool,
    hidden: Vec<Handle>,
    scale: std::cell::Cell<i32>,
}

impl Tabs {
    pub(in crate::gui) fn new(parent: Handle) -> Result<Self> {
        let init = CommonControls {
            size: size_of::<CommonControls>() as u32,
            classes: 8,
        };
        win::require(
            unsafe { InitCommonControlsEx(&init) } != 0,
            "InitCommonControlsEx",
        )?;
        let handle = create(
            parent,
            "SysTabControl32",
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | 0x04000000,
            0,
        )?;
        theme::style_tabs(handle);
        for (index, label) in [EDITOR, TITLE].into_iter().enumerate() {
            win::require(
                tab_label(handle, TCM_INSERTITEMW, index, label) >= 0,
                "TCM_INSERTITEMW",
            )?;
        }
        Ok(Self {
            handle,
            panel: 0,
            floating: 0,
            active: false,
            hidden: Vec::new(),
            scale: std::cell::Cell::new(0),
        })
    }

    pub(in crate::gui) fn localize(&self) {
        for (index, label) in [EDITOR, TITLE].into_iter().enumerate() {
            tab_label(self.handle, TCM_SETITEMW, index, label);
        }
        if self.panel != 0 {
            localize_panel(self.panel);
        }
        if self.floating != 0 {
            set_text(self.floating, &floating_title());
        }
    }

    pub(in crate::gui) fn layout(&self, width: i32, height: i32, scale: impl Fn(i32) -> i32) {
        let dpi = scale(96);
        if self.scale.replace(dpi) != dpi {
            theme::apply_font(self.handle, false);
            send(
                self.handle,
                0x132b,
                0,
                (scale(14) | (scale(5) << 16)) as isize,
            );
        }
        position(
            self.handle,
            scale(12),
            scale(3),
            width - scale(24),
            scale(32),
        );
        if self.active {
            position(self.panel, 0, scale(35), width, height - scale(35));
        }
    }

    pub(in crate::gui) fn panel(&self) -> Handle {
        if self.active { self.panel } else { 0 }
    }

    pub(in crate::gui) fn input_panel(&self) -> Handle {
        if self.floating != 0 {
            self.panel
        } else {
            self.panel()
        }
    }

    pub(in crate::gui) fn is_selection(&self, notification: isize) -> bool {
        if notification == 0 {
            return false;
        }
        let notification = unsafe { &*(notification as *const Notification) };
        notification.from == self.handle && notification.code == TCN_SELCHANGE
    }

    pub(in crate::gui) fn select(&mut self, parent: Handle) -> Result<()> {
        let active = send(self.handle, TCM_GETCURSEL, 0, 0) == 1;
        if active && self.floating != 0 {
            send(self.handle, TCM_SETCURSEL, 0, 0);
            unsafe {
                win::ShowWindow(
                    self.floating,
                    if win::IsIconic(self.floating) != 0 {
                        9
                    } else {
                        5
                    },
                );
                win::SetForegroundWindow(self.floating);
            }
            return Ok(());
        }
        if active == self.active {
            return Ok(());
        }
        if active {
            if self.panel == 0 {
                self.panel = match embedded(parent) {
                    Ok(panel) => panel,
                    Err(error) => {
                        send(self.handle, TCM_SETCURSEL, 0, 0);
                        return Err(error);
                    }
                };
            }
            let mut window = unsafe { GetWindow(parent, 5) }; // GW_CHILD
            while window != 0 {
                if window != self.handle
                    && window != self.panel
                    && unsafe { GetWindowLongPtrW(window, -16) } as u32 & WS_VISIBLE != 0
                {
                    self.hidden.push(window);
                }
                window = unsafe { GetWindow(window, 2) }; // GW_HWNDNEXT
            }
            for &window in &self.hidden {
                unsafe { win::ShowWindow(window, 0) };
            }
            unsafe { win::ShowWindow(self.panel, 8) };
            focus(self.panel);
        } else {
            if self.floating == 0 {
                reset_modifiers(self.panel);
                unsafe { win::ShowWindow(self.panel, 0) };
            }
            for window in self.hidden.drain(..) {
                if unsafe { win::IsWindow(window) } != 0 {
                    unsafe { win::ShowWindow(window, 8) };
                }
            }
        }
        self.active = active;
        Ok(())
    }

    pub(in crate::gui) fn move_panel(
        &mut self,
        editor: Handle,
        panel: Handle,
        closed_window: Handle,
    ) -> Result<()> {
        if self.panel == 0
            || panel != self.panel
            || (closed_window != 0 && closed_window != self.floating)
        {
            return Ok(());
        }
        if self.floating != 0 {
            win::require(unsafe { SetParent(panel, editor) } != 0, "SetParent")?;
            let floating = std::mem::take(&mut self.floating);
            unsafe { win::DestroyWindow(floating) };
            set_detached(panel, false);
            send(self.handle, TCM_SETCURSEL, 1, 0);
            self.select(editor)?;
        } else {
            register(FLOATING_CLASS, floating_proc, 16, 0)?;
            let window = top_window(
                FLOATING_CLASS,
                &floating_title(),
                0,
                theme::scale(editor, 1080),
                theme::scale(editor, 700),
                WS_OVERLAPPED | WS_CLIPCHILDREN,
            )?;
            unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, editor) };
            if let Err(error) = win::require(unsafe { SetParent(panel, window) } != 0, "SetParent")
            {
                unsafe { win::DestroyWindow(window) };
                return Err(error);
            }
            self.floating = window;
            send(self.handle, TCM_SETCURSEL, 0, 0);
            self.select(editor)?;
            set_detached(panel, true);
            layout_floating(window);
            unsafe { win::ShowWindow(window, 5) };
            focus(panel);
        }
        Ok(())
    }
}

impl Drop for Tabs {
    fn drop(&mut self) {
        if self.floating != 0 {
            unsafe { win::DestroyWindow(self.floating) };
        }
    }
}

fn floating_title() -> String {
    format!("{} — CmsDesk", TITLE.get())
}

fn layout_floating(window: Handle) {
    let child = unsafe { GetWindow(window, 5) }; // GW_CHILD
    if child != 0
        && unsafe { win::IsIconic(window) } == 0
        && let Ok(area) = win::rect(window, true)
    {
        position(child, 0, 0, area.width(), area.height());
    }
}

unsafe extern "system" fn floating_proc(window: Handle, message: u32, w: usize, l: isize) -> isize {
    if let Some(result) = frame_size_message(window, message, l) {
        return result;
    }
    match message {
        5 => {
            if w != 1 {
                layout_floating(window);
            } // Skip SIZE_MINIMIZED.
            0
        }
        0x10 => {
            let editor = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) };
            let panel = unsafe { GetWindow(window, 5) };
            if panel != 0
                && unsafe { win::PostMessageW(editor, MOVE_PANEL, panel as usize, window) } != 0
            {
                return 0;
            }
            unsafe { win::DefWindowProcW(window, message, w, l) }
        }
        _ => unsafe { win::DefWindowProcW(window, message, w, l) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{
        Msg, WS_OVERLAPPED, child,
        remote::{Session, activex::Client, next_generation, panel_data},
    };

    #[test]
    fn switching_tabs_preserves_the_remote_panel_and_editor_visibility() {
        let owner = create(0, "STATIC", "", WS_OVERLAPPED, 0).unwrap();
        let source = child(owner, "EDIT", "Script", 0, 0).unwrap();
        let hidden = create(owner, "STATIC", "", WS_CHILD, 0).unwrap();
        let visible = |window| unsafe { GetWindowLongPtrW(window, -16) } as u32 & WS_VISIBLE != 0;
        let mut tabs = Tabs::new(owner).unwrap();
        send(tabs.handle, TCM_SETCURSEL, 1, 0);
        tabs.select(owner).unwrap();
        let panel = tabs.panel();
        assert!(visible(panel));
        assert!(!visible(source));
        send(tabs.handle, TCM_SETCURSEL, 0, 0);
        tabs.select(owner).unwrap();
        assert!(visible(source));
        assert!(!visible(hidden));
        assert!(!visible(panel));
        send(tabs.handle, TCM_SETCURSEL, 1, 0);
        tabs.select(owner).unwrap();
        assert_eq!(tabs.panel(), panel);
        unsafe { win::DestroyWindow(owner) };
    }

    #[test]
    fn moving_panel_keeps_the_same_rdp_control_and_close_returns_it() {
        let editor = top_window("STATIC", "", 0, 900, 600, WS_OVERLAPPED).unwrap();
        let source = child(editor, "EDIT", "Script", 0, 0).unwrap();
        let mut tabs = Tabs::new(editor).unwrap();
        send(tabs.handle, TCM_SETCURSEL, 1, 0);
        tabs.select(editor).unwrap();
        tabs.layout(900, 600, |value| value);
        let panel = tabs.panel();
        let state = panel_data(panel).unwrap();
        let client = Client::new(panel, next_generation()).unwrap();
        let rdp_control = client.window();
        state.panel.borrow_mut().session = Some(Session::Connected(client));

        tabs.move_panel(editor, panel, 0).unwrap();
        let floating = tabs.floating;
        assert_eq!(tabs.panel(), 0);
        assert_eq!(tabs.input_panel(), panel);
        assert_eq!(unsafe { GetWindow(floating, 5) }, panel);
        assert_eq!(unsafe { win::IsWindow(rdp_control) }, 1);
        assert_ne!(
            unsafe { GetWindowLongPtrW(source, -16) } as u32 & WS_VISIBLE,
            0
        );

        send(floating, 0x10, 0, 0);
        let mut request = Msg::default();
        assert_ne!(
            unsafe { win::PeekMessageW(&mut request, editor, MOVE_PANEL, MOVE_PANEL, 1) },
            0
        );
        tabs.move_panel(editor, request.w as Handle, request.l)
            .unwrap();
        assert_eq!(tabs.panel(), panel);
        assert_eq!(unsafe { win::IsWindow(floating) }, 0);
        assert_eq!(
            state
                .panel
                .borrow()
                .session
                .as_ref()
                .unwrap()
                .client()
                .window(),
            rdp_control
        );

        tabs.move_panel(editor, panel, 0).unwrap();
        let floating = tabs.floating;
        drop(tabs);
        assert_eq!(unsafe { win::IsWindow(floating) }, 0);
        assert_eq!(unsafe { win::IsWindow(rdp_control) }, 0);
        unsafe { win::DestroyWindow(editor) };
    }
}
