mod activex;
mod copy;
mod keys;
mod panel;
mod session;
mod settings;
pub(super) mod tabs;
mod window;

use crate::{
    language::Result,
    localization::Translation,
    ui::{
        WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPED, WS_TABSTOP, child, create, edit_text,
        monitor_info, position, register, send, set_text, top_window,
    },
    win::{self, Handle, Msg, Rect},
};
use panel::Panel;
use session::Session;
use settings::{Field, Settings};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};

#[cfg(test)]
use session::next_generation;
#[cfg(test)]
use window::panel_data;
pub(crate) use window::start;
pub(super) use window::{
    embedded, focus, frame_size_message, has_input, localize_panel, preprocess, reset_modifiers,
    set_detached,
};

pub(super) const TITLE: Translation =
    Translation::new("Remote", "Пульт", "Control remoto", "远程控制", "रिमोट");
const CLASS: &str = "CmsDeskRemote";
const WS_CLIPSIBLINGS: u32 = 0x04000000;
const GWLP_USERDATA: i32 = -21;
const WM_SIZE: u32 = 0x0005;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const DISPLAY_TIMER: usize = 1;
const BM_GETCHECK: u32 = 0x00f0;
const BM_SETCHECK: u32 = 0x00f1;
const CONNECT: u16 = 1;
const DISCONNECT: u16 = 2;
const SAVE: u16 = 3;
const FIT: u16 = 4;
const MOVE_WINDOW: u16 = 5;
const FULLSCREEN: u16 = 6;
const MODIFIER: u16 = 10;
const KEY: u16 = 20;
const DEFAULT_PORT: u16 = 3389;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowLongPtrW(hwnd: Handle, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: Handle, index: i32, value: isize) -> isize;
    fn IsChild(parent: Handle, hwnd: Handle) -> i32;
}

#[cfg(test)]
mod tests;
