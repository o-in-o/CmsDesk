use super::{DIALOG, PICK_COORDINATES, dialog_item};
use crate::{
    language::MAX_SOURCE,
    localization::{self, text},
    theme, ui,
    ui::{edit_text, send, set_text},
    win::{self, Handle},
};
use std::time::Duration;

pub(crate) struct CoordinatePicker {
    pub(super) live: Handle,
    pub(super) status: Handle,
    pub(super) target: (Handle, u32),
    pub(super) cursor: Option<(i32, i32)>,
    pub(super) capture: Option<CoordinateCapture>,
}

impl CoordinatePicker {
    fn position(&self, mut point: win::Point) -> Option<(i32, i32)> {
        let (target, pid) = self.target;
        (target == 0
            || (win::pid(target).0 == pid
                && unsafe { win::ScreenToClient(target, &mut point) } != 0))
            .then_some((point.x, point.y))
    }
}

pub(super) struct CoordinateCapture {
    hook: Handle,
    point: Option<win::Point>,
    released: bool,
}

impl Drop for CoordinateCapture {
    fn drop(&mut self) {
        unsafe { win::UnhookWindowsHookEx(self.hook) };
    }
}

unsafe extern "system" fn coordinate_mouse(code: i32, w: usize, l: isize) -> isize {
    if code == 0 && l != 0 && matches!(w, 0x201 | 0x202) {
        let handled = DIALOG.with(|cell| {
            let Ok(mut dialog) = cell.try_borrow_mut() else {
                return false;
            };
            let Some(capture) = dialog
                .as_mut()
                .and_then(|d| d.picker.as_mut())
                .and_then(|p| p.capture.as_mut())
                .filter(|c| !c.released)
            else {
                return false;
            };
            if w == 0x201 && capture.point.is_none() {
                // The hook data is valid for the duration of this callback.
                capture.point = Some(unsafe { (*(l as *const win::MouseHook)).point });
            } else if w == 0x202 && capture.point.is_some() {
                capture.released = true;
            } else {
                return false;
            }
            true
        });
        if handled {
            return 1;
        }
    }
    unsafe { win::CallNextHookEx(0, code, w, l) }
}

pub(super) unsafe extern "system" fn dialog_proc(
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
) -> isize {
    if msg == 0x002b && l != 0 && w == 3 {
        return theme::draw_choice(l);
    }
    if let Some(result) = theme::paint_window(hwnd, msg, w, l) {
        return result;
    }
    let used = DIALOG.with(|cell| {
        let Ok(mut a) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(d) = a.as_mut().filter(|d| d.handle == hwnd) else {
            return false;
        };
        match msg {
            0x111 if d.notice && w >> 16 == 0 && matches!(w as u16, 1 | 2 | 6 | 7) => {
                d.result = Some((w as u16).to_string());
                d.done = true;
                true
            }
            0x111 if w as u16 == PICK_COORDINATES && w >> 16 == 0 => {
                if let Some(picker) = d.picker.as_mut()
                    && picker.capture.is_none()
                {
                    let hook =
                        unsafe { win::SetWindowsHookExW(14, coordinate_mouse, ui::module(), 0) };
                    if hook == 0 {
                        set_text(picker.status, text::PICK_ERROR.get());
                    } else {
                        picker.capture = Some(CoordinateCapture {
                            hook,
                            point: None,
                            released: false,
                        });
                        set_text(picker.status, text::PICK_PROMPT.get());
                    }
                }
                true
            }
            0x111 if w as u16 == 1 || (w as u16 == 3 && w >> 16 == 2 && d.choices) => {
                if d.picker.as_ref().is_some_and(|p| p.capture.is_some()) {
                    return true;
                }
                d.result = if d.choices {
                    let index = send(d.input, 0x188, 0, 0);
                    (index >= 0).then(|| index.to_string())
                } else {
                    edit_text(d.input, MAX_SOURCE).ok()
                };
                d.done = true;
                true
            }
            0x111 if w as u16 == 2 => {
                if let Some(picker) = d.picker.as_mut()
                    && picker.capture.take().is_some()
                {
                    set_text(picker.status, text::PICK_CANCELLED.get());
                } else {
                    d.done = true;
                }
                true
            }
            0x113 => {
                let locale = localization::current();
                if d.worker_locale.is_some_and(|previous| previous != locale) {
                    d.worker_locale = Some(locale);
                    let title = if d.choices { text::CHOICE } else { text::INPUT };
                    set_text(hwnd, title.for_locale(locale));
                    for (id, label) in [(1, text::OK), (2, text::CANCEL)] {
                        set_text(dialog_item(hwnd, id), label.for_locale(locale));
                    }
                }
                if let Some(picker) = d.picker.as_mut() {
                    let cursor = win::cursor().ok().and_then(|p| picker.position(p));
                    if cursor != picker.cursor {
                        picker.cursor = cursor;
                        let label = if picker.target.0 == 0 {
                            text::SCREEN.get()
                        } else {
                            text::WINDOW.get()
                        };
                        let text = cursor.map_or_else(
                            || format!("{label}   X: —   Y: —"),
                            |(x, y)| format!("{label}   X: {x}   Y: {y}"),
                        );
                        set_text(picker.live, &text);
                    }
                    if let Some(point) = picker
                        .capture
                        .as_ref()
                        .filter(|c| c.released)
                        .and_then(|c| c.point)
                    {
                        picker.capture = None;
                        if let Some((x, y)) = picker.position(point) {
                            set_text(d.input, &format!("{x}, {y}"));
                            set_text(picker.status, text::PICK_DONE.get());
                            unsafe { win::SetFocus(d.input) };
                            send(d.input, ui::EM_SETSEL, 0, -1);
                        } else {
                            set_text(picker.status, text::TARGET_UNAVAILABLE.get());
                        }
                    }
                }
                if d.timeout > 0
                    && !d.choices
                    && d.started.elapsed() >= Duration::from_millis(d.timeout.into())
                    && edit_text(d.input, MAX_SOURCE).is_ok_and(|t| t == d.initial)
                {
                    d.result = Some(d.initial.clone());
                    d.done = true;
                }
                true
            }
            0x10 => {
                d.done = true;
                true
            }
            _ => false,
        }
    });
    if used {
        0
    } else {
        unsafe { win::DefWindowProcW(hwnd, msg, w, l) }
    }
}
