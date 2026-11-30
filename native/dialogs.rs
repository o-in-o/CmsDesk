use crate::{
    language::{MAX_SOURCE, Result},
    localization::{self, Locale, text},
    ui::{
        WS_BORDER, WS_CLIPCHILDREN, WS_TABSTOP, WS_VSCROLL, child, position, register, send,
        top_window,
    },
    vm::Control,
    win::{self, Handle, Rect},
};
use std::{cell::RefCell, ptr};

mod window;
use window::{CoordinatePicker, dialog_proc};

pub(crate) enum Input<'a> {
    Text(&'a str),
    Script(&'a str),
    ReadOnly(&'a str),
    Coordinates(&'a str, (Handle, u32)),
    Choices(&'a [String], usize),
    Notice(&'a [(u16, &'a str)]),
}

pub(crate) const PICK_COORDINATES: u16 = 4;

pub(super) struct Dialog {
    pub(super) handle: Handle,
    pub(super) input: Handle,
    pub(super) choices: bool,
    pub(super) worker_locale: Option<Locale>,
    pub(super) notice: bool,
    pub(super) picker: Option<CoordinatePicker>,
    pub(super) initial: String,
    pub(super) timeout: u32,
    pub(super) started: std::time::Instant,
    pub(super) result: Option<String>,
    pub(super) done: bool,
}
thread_local! {pub(super) static DIALOG: RefCell<Option<Dialog>> = const { RefCell::new(None) };}

#[link(name = "user32")]
unsafe extern "system" {
    fn AdjustWindowRectExForDpi(rect: *mut Rect, style: u32, menu: i32, ex: u32, dpi: u32) -> i32;
    fn IsChild(parent: Handle, window: Handle) -> i32;
    fn IsWindowEnabled(window: Handle) -> i32;
    fn GetDlgItem(hwnd: Handle, id: i32) -> Handle;
    fn MessageBeep(kind: u32) -> i32;
}

pub(crate) fn error(h: Handle, msg: &str) {
    notice(h, "CmsDesk", msg, 0x10);
}

pub(crate) fn notice(owner: Handle, title: &str, message: &str, icon: u32) {
    let actions = [(1, text::OK.get())];
    unsafe { MessageBeep(icon) };
    if dialog(owner, title, message, Input::Notice(&actions), 0, None).is_err() {
        win::box_message(owner, message, title, icon);
    }
}

pub(crate) fn script_input(
    prompt: &str,
    initial: &str,
    timeout: u32,
    control: &Control,
) -> Result<String> {
    Ok(dialog(
        0,
        text::INPUT.get(),
        prompt,
        Input::Text(initial),
        timeout,
        Some(control),
    )?
    .unwrap_or_default())
}

pub(crate) fn script_choice(prompt: &str, items: &[String], control: &Control) -> Result<i32> {
    Ok(dialog(
        0,
        text::CHOICE.get(),
        prompt,
        Input::Choices(items, 0),
        0,
        Some(control),
    )?
    .and_then(|s| s.parse::<i32>().ok())
    .map_or(0, |x| x + 1))
}

pub(crate) fn dialog(
    parent: Handle,
    title: &str,
    prompt: &str,
    input: Input<'_>,
    timeout: u32,
    control: Option<&Control>,
) -> Result<Option<String>> {
    const STYLE: u32 = 0x00c80000 | WS_CLIPCHILDREN;
    register("CmsDeskDialog", dialog_proc, 16, 0)?;
    let choices = matches!(input, Input::Choices(..));
    let read_only = matches!(input, Input::ReadOnly(_));
    let script = matches!(input, Input::Script(_) | Input::ReadOnly(_));
    let coordinates = matches!(input, Input::Coordinates(..));
    let notice = matches!(input, Input::Notice(_));
    let worker_locale = control.map(|_| localization::current());
    let title = worker_locale.map_or(title, |locale| {
        let title = if choices { text::CHOICE } else { text::INPUT };
        title.for_locale(locale)
    });
    let window = top_window("CmsDeskDialog", title, parent, 560, 180, STYLE)?;
    let disable_owner = parent != 0 && unsafe { IsWindowEnabled(parent) } != 0;
    let execute = (|| -> Result<Option<String>> {
        let d = |px| crate::theme::scale(window, px);
        let width = d(560);
        let label = child(window, "STATIC", prompt, 0x80, 0)?;
        crate::theme::apply_font(label, false);
        let prompt_height = crate::theme::text_height(label, prompt, width - d(32)).max(d(20));
        let long_notice = notice && prompt_height > d(180);
        let prompt_height = prompt_height.min(d(180));
        let input_y = if notice { d(14) } else { d(26) + prompt_height };
        let input_height = match input {
            Input::Choices(..) | Input::Script(_) | Input::ReadOnly(_) => d(190),
            Input::Text(_) | Input::Coordinates(..) => d(28),
            Input::Notice(_) => prompt_height,
        };
        let button_y = input_y + input_height + d(if coordinates { 76 } else { 14 });
        let mut bounds = Rect {
            right: width,
            bottom: button_y + d(46),
            ..Rect::default()
        };
        win::require(
            unsafe { AdjustWindowRectExForDpi(&mut bounds, STYLE, 0, 0, d(96) as u32) } != 0,
            "AdjustWindowRectExForDpi",
        )?;
        let old = win::rect(window, false)?;
        position(
            window,
            old.left + (old.width() - bounds.width()) / 2,
            old.top + (old.height() - bounds.height()) / 2,
            bounds.width(),
            bounds.height(),
        );
        if long_notice {
            unsafe { win::DestroyWindow(label) };
        } else {
            position(label, d(16), d(14), width - d(32), prompt_height);
        }
        let input_ctl = match input {
            Input::Text(value)
            | Input::Coordinates(value, _)
            | Input::Script(value)
            | Input::ReadOnly(value) => {
                let style = if script { WS_VSCROLL | 0x1044 } else { 0x80 }
                    | if read_only { 0x800 } else { 0 };
                let h = child(window, "EDIT", value, WS_BORDER | WS_TABSTOP | style, 3)?;
                crate::theme::field(h, script, true);
                send(h, 0x00c5, MAX_SOURCE, 0);
                send(h, crate::ui::EM_SETSEL, 0, if read_only { 0 } else { -1 });
                h
            }
            Input::Choices(values, selected) => {
                let h = child(
                    window,
                    "LISTBOX",
                    "",
                    WS_BORDER | WS_TABSTOP | WS_VSCROLL | 0x151,
                    3,
                )?;
                crate::theme::field(h, false, false);
                send(h, 0x01a0, 0, d(25) as isize);
                for value in values {
                    send(h, 0x180, 0, win::wide(value).as_ptr() as isize);
                }
                send(h, 0x186, selected, 0);
                h
            }
            Input::Notice(_) if long_notice => {
                let message = prompt.replace("\r\n", "\n").replace('\n', "\r\n");
                let h = child(
                    window,
                    "EDIT",
                    &message,
                    WS_BORDER | WS_TABSTOP | WS_VSCROLL | 0x0844,
                    3,
                )?;
                crate::theme::field(h, false, true);
                h
            }
            Input::Notice(_) => 0,
        };
        if input_ctl != 0 {
            position(input_ctl, d(16), input_y, width - d(32), input_height);
        }
        let picker = if let Input::Coordinates(_, target) = input {
            let button = child(
                window,
                "BUTTON",
                text::PICK_POSITION.get(),
                WS_TABSTOP,
                PICK_COORDINATES,
            )?;
            crate::theme::button(button, false);
            position(button, d(16), input_y + d(36), d(164), d(28));
            let label = if target.0 == 0 {
                text::SCREEN.get()
            } else {
                text::WINDOW.get()
            };
            let live = child(window, "STATIC", &format!("{label}   X: —   Y: —"), 0, 0)?;
            crate::theme::apply_font(live, false);
            position(live, d(192), input_y + d(41), width - d(208), d(23));
            let status = child(window, "STATIC", "", 0, 0)?;
            crate::theme::apply_font(status, false);
            position(status, d(16), input_y + d(69), width - d(32), d(28));
            Some(CoordinatePicker {
                live,
                status,
                target,
                cursor: None,
                capture: None,
            })
        } else {
            None
        };
        let locale = worker_locale.unwrap_or_else(localization::current);
        let default_actions = [
            (1, text::OK.for_locale(locale)),
            (2, text::CANCEL.for_locale(locale)),
        ];
        let actions = if read_only {
            &default_actions[..1]
        } else if let Input::Notice(actions) = input {
            actions
        } else {
            &default_actions
        };
        let mut first_button = 0;
        for (index, &(id, label)) in actions.iter().enumerate() {
            let primary = index == 0;
            let button = child(window, "BUTTON", label, WS_TABSTOP | u32::from(primary), id)?;
            crate::theme::button(button, primary);
            position(
                button,
                width - d(16) - d(104) * (actions.len() - index) as i32 + d(8),
                button_y,
                d(96),
                d(30),
            );
            if primary {
                first_button = button;
            }
        }
        let initial = if let Input::Text(v) | Input::Coordinates(v, _) = input {
            v.to_owned()
        } else {
            String::new()
        };
        if coordinates || timeout > 0 || control.is_some() {
            win::require(
                unsafe { win::SetTimer(window, 1, 50, ptr::null()) } != 0,
                "SetTimer",
            )?;
        }
        let previous = DIALOG.replace(Some(Dialog {
            handle: window,
            input: input_ctl,
            choices,
            worker_locale,
            notice,
            picker,
            initial,
            timeout,
            started: std::time::Instant::now(),
            result: None,
            done: false,
        }));
        unsafe {
            if disable_owner {
                win::EnableWindow(parent, 0);
            }
            win::ShowWindow(window, 5);
            win::SetFocus(if notice { first_button } else { input_ctl });
        }
        let mut msg = win::Msg::default();
        while DIALOG.with_borrow(|d| d.as_ref().is_some_and(|d| !d.done)) {
            if control.is_some_and(Control::stopped) {
                break;
            }
            let n = unsafe { win::GetMessageW(&mut msg, 0, 0, 0) };
            if n <= 0 {
                if n == 0 {
                    unsafe {
                        win::PostQuitMessage(msg.w as i32);
                    }
                }
                break;
            }
            if msg.message == 0x100
                && matches!(msg.w, 13 | 27)
                && (msg.hwnd == window || unsafe { IsChild(window, msg.hwnd) } != 0)
            {
                if script && msg.w == 13 && msg.hwnd == input_ctl {
                    unsafe {
                        win::TranslateMessage(&msg);
                        win::DispatchMessageW(&msg);
                    }
                    continue;
                }
                let focus_id = unsafe { win::GetDlgCtrlID(msg.hwnd) } as u16;
                let command = if msg.w == 27 {
                    2
                } else if actions.iter().any(|&(id, _)| id == focus_id)
                    || coordinates && focus_id == PICK_COORDINATES
                {
                    focus_id
                } else {
                    actions[0].0
                };
                send(window, 0x111, command.into(), 0);
                continue;
            }
            if unsafe { win::IsDialogMessageW(window, &mut msg) } == 0 {
                unsafe {
                    win::TranslateMessage(&msg);
                    win::DispatchMessageW(&msg);
                }
            }
        }
        Ok(DIALOG.replace(previous).and_then(|d| d.result))
    })();
    unsafe {
        if disable_owner {
            win::EnableWindow(parent, 1);
        }
        win::DestroyWindow(window);
        if disable_owner {
            win::SetForegroundWindow(parent);
        }
    }
    if control.is_some_and(Control::stopped) {
        Err(text::STOPPED.get().into())
    } else {
        execute
    }
}

#[cfg(test)]
pub(crate) fn active_controls() -> Option<(Handle, Handle)> {
    DIALOG.with_borrow(|state| state.as_ref().map(|dialog| (dialog.handle, dialog.input)))
}

pub(super) fn dialog_item(hwnd: Handle, id: i32) -> Handle {
    unsafe { GetDlgItem(hwnd, id) }
}
