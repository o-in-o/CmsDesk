use crate::{
    language::Result,
    localization::text,
    win::{self, Handle, Rect},
};
use std::{fs, io::Read, mem, path::PathBuf, ptr};

pub(super) const CALLBACK: u32 = 0x8001;
const ICON_ID: u32 = 1;
const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIM_SETFOCUS: u32 = 3;
const NIM_SETVERSION: u32 = 4;
const VERSION: u32 = 4;
const OPEN: u32 = 1;
const EXIT: u32 = 2;

#[repr(C)]
struct NotifyIconData {
    size: u32,
    owner: Handle,
    id: u32,
    flags: u32,
    callback: u32,
    icon: Handle,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: [u32; 4],
    balloon_icon: Handle,
}

#[repr(C)]
struct NotifyIconIdentifier {
    size: u32,
    owner: Handle,
    id: u32,
    guid: [u32; 4],
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn Shell_NotifyIconW(action: u32, data: *mut NotifyIconData) -> i32;
    fn Shell_NotifyIconGetRect(icon: *const NotifyIconIdentifier, rect: *mut Rect) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn ShowOwnedPopups(owner: Handle, show: i32) -> i32;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        owner: Handle,
        rect: *const Rect,
    ) -> u32;
    fn DestroyMenu(menu: Handle) -> i32;
    fn DialogBoxParamW(
        module: Handle,
        name: *const u16,
        owner: Handle,
        procedure: win::WndProc,
        parameter: isize,
    ) -> isize;
    fn EndDialog(dialog: Handle, result: isize) -> i32;
    fn SetDlgItemTextW(dialog: Handle, id: i32, text: *const u16) -> i32;
}

pub(super) struct Tray {
    pub(super) enabled: bool,
    pub(super) taskbar_created: u32,
    hidden: bool,
    preference: Option<PathBuf>,
}

pub(super) enum Action {
    Minimize,
    Exit,
    Cancel,
}

impl Tray {
    pub(super) fn new(preference: Option<PathBuf>) -> Self {
        let mut value = Vec::new();
        if let Some(path) = &preference
            && let Ok(file) = fs::File::open(path)
        {
            let _ = file.take(2).read_to_end(&mut value);
        }
        Self {
            enabled: value != b"0",
            taskbar_created: unsafe {
                RegisterWindowMessageW(win::wide("TaskbarCreated").as_ptr())
            },
            hidden: false,
            preference,
        }
    }

    pub(super) fn toggle(&mut self) -> Result<()> {
        let enabled = !self.enabled;
        if let Some(path) = &self.preference {
            let save = || -> Result<()> {
                if let Some(dir) = path.parent() {
                    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                win::save_file(path, if enabled { b"1" } else { b"0" })
            };
            save().map_err(|e| format!("{}\n{e}", text::TRAY_SAVE_ERROR.get()))?;
        }
        self.enabled = enabled;
        Ok(())
    }

    pub(super) fn hide(&mut self, owner: Handle) -> bool {
        if self.hidden {
            return true;
        }
        if !add_icon(owner) {
            return false;
        }
        self.hidden = true;
        unsafe {
            ShowOwnedPopups(owner, 0);
            win::ShowWindow(owner, 0);
        }
        true
    }

    pub(super) fn show(&mut self, owner: Handle) {
        if self.hidden {
            self.hidden = false;
            unsafe {
                let show = if win::IsIconic(owner) != 0 { 9 } else { 5 };
                win::ShowWindow(owner, show);
                ShowOwnedPopups(owner, 1);
                win::SetForegroundWindow(owner);
            }
            remove_icon(owner);
        }
    }

    pub(super) fn taskbar_recreated(&mut self, owner: Handle) {
        if self.hidden && !add_icon(owner) {
            self.show(owner);
        }
    }

    pub(super) fn callback(&mut self, owner: Handle, event: isize) -> Result<bool> {
        if !self.hidden || (event as u32 >> 16) != ICON_ID {
            return Ok(false);
        }
        match event as u16 {
            0x0202 | 0x0400 | 0x0401 => self.show(owner), // WM_LBUTTONUP / NIN_SELECT / NIN_KEYSELECT
            0x007b => match popup(owner)? {
                // WM_CONTEXTMENU
                OPEN => self.show(owner),
                EXIT => return Ok(true),
                _ => {
                    notify(owner, NIM_SETFOCUS);
                }
            },
            _ => {}
        }
        Ok(false)
    }
}

fn icon_data(owner: Handle) -> NotifyIconData {
    let mut data: NotifyIconData = unsafe { mem::zeroed() };
    data.size = mem::size_of::<NotifyIconData>() as u32;
    data.owner = owner;
    data.id = ICON_ID;
    data
}

fn notify(owner: Handle, action: u32) -> bool {
    unsafe { Shell_NotifyIconW(action, &mut icon_data(owner)) != 0 }
}

pub(super) fn remove_icon(owner: Handle) {
    notify(owner, NIM_DELETE);
}

fn add_icon(owner: Handle) -> bool {
    let mut data = icon_data(owner);
    data.flags = 0x87; // NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP
    data.callback = CALLBACK;
    data.icon = unsafe { win::SendMessageW(owner, 0x007f, 0, 0) }; // WM_GETICON, ICON_SMALL
    if data.icon == 0 {
        data.icon =
            unsafe { win::LoadIconW(super::module(), super::APP_ICON_RESOURCE as *const u16) };
    }
    let tip = win::wide("CmsDesk");
    data.tip[..tip.len()].copy_from_slice(&tip);
    if data.icon == 0 || unsafe { Shell_NotifyIconW(NIM_ADD, &mut data) } == 0 {
        return false;
    }
    data.version = VERSION;
    if unsafe { Shell_NotifyIconW(NIM_SETVERSION, &mut data) } != 0 {
        return true;
    }
    remove_icon(owner);
    false
}

fn popup(owner: Handle) -> Result<u32> {
    let menu = unsafe { win::CreatePopupMenu() };
    win::require(menu != 0, "CreatePopupMenu")?;
    let result = (|| {
        for (id, label) in [(OPEN, text::OPEN_APP.get()), (EXIT, text::EXIT.get())] {
            win::require(
                unsafe { win::AppendMenuW(menu, 0, id as usize, win::wide(label).as_ptr()) } != 0,
                "AppendMenuW",
            )?;
        }
        let icon = NotifyIconIdentifier {
            size: mem::size_of::<NotifyIconIdentifier>() as u32,
            owner,
            id: ICON_ID,
            guid: [0; 4],
        };
        let mut rect = Rect::default();
        let (x, y) = if unsafe { Shell_NotifyIconGetRect(&icon, &mut rect) } >= 0 {
            (rect.left + rect.width() / 2, rect.bottom)
        } else {
            let point = win::cursor()?;
            (point.x, point.y)
        };
        unsafe {
            win::SetForegroundWindow(owner);
            let selection = TrackPopupMenu(menu, 0x0102, x, y, 0, owner, ptr::null());
            win::PostMessageW(owner, 0, 0, 0);
            Ok(selection)
        }
    })();
    unsafe { DestroyMenu(menu) };
    result
}

pub(super) fn close_dialog(owner: Handle) -> Result<Action> {
    let resource = ptr::without_provenance(2);
    let choice = unsafe { DialogBoxParamW(super::module(), resource, owner, close_proc, 0) };
    match choice {
        -1 => Err(text::CLOSE_DIALOG_ERROR.get().into()),
        100 => Ok(Action::Minimize),
        1 => Ok(Action::Exit),
        _ => Ok(Action::Cancel),
    }
}

unsafe extern "system" fn close_proc(dialog: Handle, message: u32, w: usize, _: isize) -> isize {
    let button = w & 0xffff;
    match message {
        0x0110 => {
            for (id, label) in [
                (101, text::TRAY_CLOSE_PROMPT.get()),
                (100, text::MINIMIZE_BUTTON.get()),
                (1, text::EXIT.get()),
                (2, text::CANCEL.get()),
            ] {
                unsafe { SetDlgItemTextW(dialog, id, win::wide(label).as_ptr()) };
            }
            super::theme::style_native_dialog(dialog, 100);
            return 1;
        }
        0x0111 if matches!(button, 100 | 1 | 2) => unsafe { EndDialog(dialog, button as isize) },
        0x0010 => unsafe { EndDialog(dialog, 2) },
        _ => return 0,
    };
    1
}
