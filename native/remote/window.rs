use super::*;
use crate::theme;

pub(super) struct WindowState {
    pub(super) panel: RefCell<Panel>,
    pub(super) events: RefCell<VecDeque<(usize, isize)>>,
    pub(super) layout_pending: Cell<bool>,
    pub(super) locale_pending: Cell<bool>,
}

fn attach(window: Handle, editor: Handle) -> Result<()> {
    let mut panel = Panel::new(window, editor)?;
    panel.layout();
    let data = Rc::into_raw(Rc::new(WindowState {
        panel: RefCell::new(panel),
        events: RefCell::default(),
        layout_pending: Cell::new(false),
        locale_pending: Cell::new(false),
    }));
    unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, data as isize) };
    Ok(())
}

pub(super) fn panel_data(window: Handle) -> Option<Rc<WindowState>> {
    let pointer = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const WindowState;
    if pointer.is_null() {
        return None;
    }
    unsafe {
        Rc::increment_strong_count(pointer);
        Some(Rc::from_raw(pointer))
    }
}

pub(crate) fn localize_panel(window: Handle) {
    if let Some(state) = panel_data(window) {
        if let Ok(panel) = state.panel.try_borrow() {
            panel.localize();
        } else {
            state.locale_pending.set(true);
        }
    }
}

unsafe extern "system" fn panel_proc(window: Handle, message: u32, w: usize, l: isize) -> isize {
    if let Some(result) = theme::paint_window(window, message, w, l) {
        return result;
    }
    if message == 2 {
        let pointer = unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, 0) } as *const WindowState;
        if !pointer.is_null() {
            let panel = unsafe { Rc::from_raw(pointer) };
            if let Ok(mut panel) = panel.panel.try_borrow_mut() {
                panel.disconnect();
            }
        }
        return 0;
    }
    let button_click = message == WM_COMMAND && w >> 16 == 0 && l != 0;
    let display_timer = message == WM_TIMER && w == DISPLAY_TIMER;
    // Default handling of WM_WINDOWPOSCHANGED sends WM_SIZE synchronously.
    // Delegate it before borrowing the panel so the nested layout can run.
    if !button_click && !display_timer && !matches!(message, WM_SIZE | activex::WM_EVENT) {
        return unsafe { win::DefWindowProcW(window, message, w, l) };
    }
    let Some(state) = panel_data(window) else {
        return unsafe { win::DefWindowProcW(window, message, w, l) };
    };
    if message == WM_SIZE {
        state.layout_pending.set(true);
    } else if message == activex::WM_EVENT {
        state.events.borrow_mut().push_back((w, l));
    }
    if let Ok(mut panel) = state.panel.try_borrow_mut() {
        if button_click && let Err(error) = panel.command(w as u16) {
            panel.status(&error);
        }
        if display_timer {
            panel.sync_display();
        }
        // COM can deliver a resize or session event in a nested message loop.
        loop {
            if state.locale_pending.replace(false) {
                panel.localize();
            }
            if state.layout_pending.replace(false) {
                panel.layout();
            }
            let event = state.events.borrow_mut().pop_front();
            if let Some((generation, packet)) = event {
                panel.event(generation, packet);
            } else if !state.layout_pending.get() {
                break;
            }
        }
    }
    0
}

pub(crate) fn embedded(parent: Handle) -> Result<Handle> {
    register(CLASS, panel_proc, 16, 0)?;
    let window = create(
        parent,
        CLASS,
        "",
        WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
        0,
    )?;
    if let Err(error) = attach(window, parent) {
        unsafe { win::DestroyWindow(window) };
        return Err(error);
    }
    Ok(window)
}

unsafe extern "system" fn standalone_proc(
    window: Handle,
    message: u32,
    w: usize,
    l: isize,
) -> isize {
    if message == 2 {
        unsafe {
            panel_proc(window, message, w, l);
            win::PostQuitMessage(0);
        }
        return 0;
    }
    frame_size_message(window, message, l)
        .unwrap_or_else(|| unsafe { panel_proc(window, message, w, l) })
}

pub(crate) fn frame_size_message(window: Handle, message: u32, l: isize) -> Option<isize> {
    match message {
        0x24 => {
            let points = unsafe { &mut *(l as *mut [win::Point; 5]) };
            let dpi = unsafe { win::GetDpiForWindow(window) }.max(96) as i32;
            points[3].x = 640 * dpi / 96;
            points[3].y = 390 * dpi / 96;
        }
        0x02e0 => {
            let r = unsafe { &*(l as *const Rect) };
            position(window, r.left, r.top, r.width(), r.height());
        }
        _ => return None,
    }
    Some(0)
}

pub(crate) fn start() -> Result<()> {
    const CLASS: &str = "CmsDeskRemoteStandalone";
    register(CLASS, standalone_proc, 16, 0)?;
    let window = top_window(
        CLASS,
        &format!("{} — CmsDesk", TITLE.get()),
        0,
        1050,
        670,
        WS_OVERLAPPED | WS_CLIPCHILDREN,
    )?;
    if let Err(error) = attach(window, 0) {
        unsafe { win::DestroyWindow(window) };
        return Err(error);
    }
    unsafe { win::ShowWindow(window, 5) };
    let mut message = Msg::default();
    loop {
        let result = unsafe { win::GetMessageW(&mut message, 0, 0, 0) };
        if result == 0 {
            return Ok(());
        }
        win::require(result > 0, "GetMessageW")?;
        if preprocess(window, &mut message) {
            continue;
        }
        unsafe {
            win::TranslateMessage(&message);
            win::DispatchMessageW(&message);
        }
    }
}

pub(crate) fn preprocess(window: Handle, message: &mut Msg) -> bool {
    if !has_input(window, message.hwnd) {
        return false;
    }
    let Some(data) = panel_data(window) else {
        return false;
    };
    let host = data.panel.try_borrow().ok().and_then(|panel| {
        panel
            .session
            .as_ref()
            .map(|session| session.client().window())
    });
    if host.is_some_and(|host| has_input(host, message.hwnd)) {
        return false;
    }
    // Use normal Win32 keyboard navigation for the settings and buttons.
    if message.message == 0x100 && message.w == 9 {
        return unsafe { win::IsDialogMessageW(window, message) } != 0;
    }
    false
}

pub(crate) fn has_input(window: Handle, target: Handle) -> bool {
    window != 0 && (window == target || unsafe { IsChild(window, target) } != 0)
}

pub(crate) fn set_detached(window: Handle, detached: bool) {
    if let Some(state) = panel_data(window)
        && let Ok(panel) = state.panel.try_borrow()
    {
        panel.detached.set(detached);
        panel.update_window_button();
    }
}

pub(crate) fn focus(window: Handle) {
    if let Some(data) = panel_data(window)
        && let Ok(panel) = data.panel.try_borrow()
    {
        let control = if panel.session.is_some() {
            panel.disconnect
        } else {
            panel.server.input
        };
        unsafe { win::SetFocus(control) };
    }
}

pub(crate) fn reset_modifiers(window: Handle) {
    if let Some(data) = panel_data(window)
        && let Ok(panel) = data.panel.try_borrow()
    {
        panel.reset_modifiers();
    }
}
