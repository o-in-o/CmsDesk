use crate::dialogs::{Input, dialog, error, notice};
use crate::localization::{self, Locale, Translation, text};
use crate::theme;
use crate::ui::{
    APP_ICON_RESOURCE, EM_EMPTYUNDOBUFFER, EM_REPLACESEL, EM_SETREADONLY, EM_SETSEL,
    EM_STOPGROUPTYPING, EM_UNDO, RDW_ALLCHILDREN, RDW_ERASE, RDW_INVALIDATE, WS_CHILD,
    WS_CLIPCHILDREN, WS_HSCROLL, WS_OVERLAPPED, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL, child, create,
    edit_text, file_dialog, font, module, position, register, send, set_text, top_window,
};
use crate::{
    language::{self, MAX_SOURCE, Result},
    protocol::Request,
    recorder,
    win::{self, Handle, Msg, Rect},
};
#[path = "editor_view.rs"]
mod editor_view;
use editor_view::{OUTLINE, REFRESH, View};
#[path = "editor_search.rs"]
mod editor_search;
use editor_search::Search;
#[path = "editor_flow.rs"]
mod editor_flow;
#[path = "recent_files.rs"]
mod recent_files;
use recent_files::{LIMIT as RECENT_LIMIT, RecentFiles};
#[path = "recovery.rs"]
mod recovery;
#[path = "remote/mod.rs"]
pub(crate) mod remote;
#[path = "tray.rs"]
mod tray;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    ptr,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};
use tray::Tray;

const NEW: u16 = 101;
const OPEN: u16 = 102;
const SAVE: u16 = 103;
const SAVE_AS: u16 = 104;
const EXIT: u16 = 105;
const RUN: u16 = 106;
const PAUSE: u16 = 107;
const STOP: u16 = 108;
const CHECK: u16 = 109;
const RECORD: u16 = 110;
const RECORD_MOVE: u16 = 111;
const RECORD_RELATIVE: u16 = 142;
const WINDOWS: u16 = 112;
const COORDS: u16 = 113;
const SEARCH: u16 = 114;
const CLEAR: u16 = 115;
const LOG_SAVE: u16 = 116;
const TOP: u16 = 117;
const GEOMETRY: u16 = 118;
const TEMPLATES: u16 = 120;
const FIND_NEXT: u16 = 119;
const FLOW: u16 = 125;
const UNDO: u16 = 127;
const SOURCE: u16 = 130;
const RUN_OPTIONS: u16 = 141;
const INTERFACE_LANGUAGE: u16 = 144;
const MINIMIZE_TO_TRAY: u16 = 143;
const MODULES: u16 = 145;
const GO_TO_ERROR: u16 = 146;
const STEP: u16 = 147;
const VARIABLES: u16 = 148;
const ABOUT: u16 = 149;
const FIRST_RECENT: u16 = 150;
const LAST_RECENT: u16 = FIRST_RECENT + RECENT_LIMIT as u16 - 1;
const START_WITH_WINDOWS: u16 = LAST_RECENT + 1;
const RUN_LAST_AT_STARTUP: u16 = LAST_RECENT + 2;
const MF_GRAYED: u32 = 0x0001;
const MF_CHECKED: u32 = 0x0008;
const MF_POPUP: u32 = 0x0010;
const MF_BYPOSITION: u32 = 0x0400;
const TICK: usize = 1;
const MODULE_DOWNLOAD_TICK: usize = 3;
const RECOVERY_TICK: usize = 4;
const WM_CLOSE: u32 = 0x0010;
const WM_SYSCOMMAND: u32 = 0x0112;
const SC_MINIMIZE: usize = 0xf020;
const FINISH_EXIT: u32 = 0x8002;
const SHOW_VARIABLES: u32 = 0x8003;
const SHOW_ABOUT: u32 = 0x8004;
const GLOBAL_HOTKEYS: [(u16, u32, &str); 4] = [
    (STOP, 0x77, "Ctrl+Alt+F8"),
    (RUN, 0x78, "Ctrl+Alt+F9"),
    (PAUSE, 0x79, "Ctrl+Alt+F10"),
    (RECORD, 0x7a, "Ctrl+Alt+F11"),
];
const TPM_NONOTIFY: u32 = 0x0080;
const TPM_RETURNCMD: u32 = 0x0100;

#[link(name = "user32")]
unsafe extern "system" {
    fn AllowSetForegroundWindow(pid: u32) -> i32;
    fn CheckMenuItem(menu: Handle, id: u32, flags: u32) -> u32;
    fn EnableMenuItem(menu: Handle, id: u32, flags: u32) -> i32;
    fn GetMenu(hwnd: Handle) -> Handle;
    fn ModifyMenuW(menu: Handle, item: u32, flags: u32, id: usize, label: *const u16) -> i32;
    fn DrawMenuBar(hwnd: Handle) -> i32;
    fn InsertMenuW(menu: Handle, item: u32, flags: u32, id: usize, label: *const u16) -> i32;
    fn GetMenuItemCount(menu: Handle) -> i32;
    fn DeleteMenu(menu: Handle, item: u32, flags: u32) -> i32;
    fn DestroyMenu(menu: Handle) -> i32;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        owner: Handle,
        exclude: *const Rect,
    ) -> u32;
    fn MessageBeep(kind: u32) -> i32;
    fn IsChild(parent: Handle, window: Handle) -> i32;
    fn IsWindowEnabled(window: Handle) -> i32;
    fn RedrawWindow(hwnd: Handle, rect: *const Rect, region: Handle, flags: u32) -> i32;
}

mod commands;
mod files;
mod flow;
mod job;
mod layout;
mod log;
mod menu;
mod modules_panel;
mod run;
mod sign_in;
#[cfg(test)]
mod tests;
mod window;

use job::{ErrorLocation, Job, LogLine, RunOptions};
pub(crate) use window::start;

struct Editor {
    hwnd: Handle,
    tabs: remote::tabs::Tabs,
    source: Handle,
    log: Handle,
    status: Handle,
    status_translation: RefCell<Option<(Translation, Option<String>)>>,
    view: View,
    flow: editor_flow::View,
    flow_button: Handle,
    toolbar: Vec<(Handle, i32)>,
    run: Handle,
    run_options_button: Handle,
    run_options: RunOptions,
    check: Handle,
    pause: Handle,
    stop: Handle,
    record: Handle,
    path: Option<PathBuf>,
    document: u64,
    recent_menu: Handle,
    debug_menu: Handle,
    recent: RecentFiles,
    recovery: Option<recovery::Recovery>,
    recovery_active: Cell<bool>,
    language_preference: Option<PathBuf>,
    tray: Tray,
    title: String,
    arguments: String,
    saved_source: String,
    dirty: bool,
    opening: bool,
    close_after_stop: bool,
    job: Option<Job>,
    module_download: Option<Receiver<Result<()>>>,
    recording: bool,
    record_move: bool,
    record_relative: bool,
    target: (Handle, u32),
    show_log: bool,
    pin: bool,
    lines: VecDeque<LogLine>,
    search: Search,
}
thread_local! {static EDITOR:RefCell<Option<Editor>>=const{RefCell::new(None)};}

impl Editor {
    fn new(hwnd: Handle, arguments: String) -> Result<Self> {
        let mut toolbar = Vec::new();
        let mut button = |label, w, id| -> Result<Handle> {
            let h = editor_view::button(hwnd, label, id)?;
            toolbar.push((h, w));
            Ok(h)
        };
        let run = button(text::RUN.get(), 126, RUN)?;
        let run_options_button = button(text::RUN_OPTIONS.get(), 38, RUN_OPTIONS)?;
        let pause = button(text::PAUSE.get(), 100, PAUSE)?;
        let stop = button(text::STOP.get(), 76, STOP)?;
        let record = button(text::RECORD.get(), 105, RECORD)?;
        let check = button(text::CHECK.get(), 104, CHECK)?;
        let target_button = button(text::DESKTOP.get(), 136, WINDOWS)?;
        let flow_button = button(text::FLOW.get(), 85, FLOW)?;
        let source = child(
            hwnd,
            "RICHEDIT50W",
            "",
            WS_TABSTOP | WS_VSCROLL | WS_HSCROLL | 4 | 0x40 | 0x80 | 0x100 | 0x1000,
            SOURCE,
        )?;
        font(source, true);
        send(source, 0x0435, 0, MAX_SOURCE as isize);
        send(source, 0x0445, 0, 1);
        let log = child(
            hwnd,
            "EDIT",
            "",
            WS_VSCROLL | WS_HSCROLL | 4 | 0x40 | 0x80 | 0x800,
            editor_view::JOURNAL,
        )?;
        font(log, true);
        let status = child(
            hwnd,
            "STATIC",
            &format!("   {}", text::READY.get()),
            0x200 | 0x4000,
            editor_view::STATUS,
        )?;
        let view = View::new(hwnd, source, log, target_button)?;
        let flow = editor_flow::View::new(hwnd)?;
        let settings_dir = localization::settings_dir();
        let tray = Tray::new(
            settings_dir
                .as_ref()
                .map(|dir| dir.join("minimize-to-tray.txt")),
        );
        let mut e = Self {
            hwnd,
            tabs: remote::tabs::Tabs::new(hwnd)?,
            source,
            log,
            status,
            status_translation: RefCell::new(Some((text::READY, None))),
            view,
            flow,
            flow_button,
            toolbar,
            run,
            run_options_button,
            run_options: RunOptions::default(),
            check,
            pause,
            stop,
            record,
            path: None,
            document: 0,
            recent_menu: 0,
            debug_menu: 0,
            recent: RecentFiles::new(settings_dir.map(|dir| dir.join("recent-files.txt"))),
            recovery: None,
            recovery_active: Cell::new(false),
            language_preference: localization::preference_path(),
            tray,
            title: String::new(),
            arguments,
            saved_source: String::new(),
            dirty: false,
            opening: false,
            close_after_stop: false,
            job: None,
            module_download: None,
            recording: false,
            record_move: false,
            record_relative: true,
            target: (0, 0),
            show_log: true,
            pin: false,
            lines: VecDeque::new(),
            search: Search::new(hwnd)?,
        };
        e.rebuild_menu()?;
        e.update_controls();
        e.layout();
        Ok(e)
    }
    fn request_close(&mut self) -> Result<()> {
        if self.close_after_stop {
            return Ok(());
        }
        if !self.tray.enabled {
            return self.close();
        }
        match tray::close_dialog(self.hwnd)? {
            tray::Action::Minimize => {
                if !self.tray.hide(self.hwnd) {
                    unsafe { win::ShowWindow(self.hwnd, 6) };
                }
                Ok(())
            }
            tray::Action::Exit => self.close(),
            tray::Action::Cancel => Ok(()),
        }
    }
    fn close(&mut self) -> Result<()> {
        if let Some(job) = &mut self.job {
            self.close_after_stop = true;
            job.stop();
            return Ok(());
        }
        if self.recording {
            self.finish_recording();
        }
        if self.is_modified() {
            self.tray.show(self.hwnd);
        }
        if self.allow_replace()? {
            self.clear_recovery();
            unsafe {
                win::DestroyWindow(self.hwnd);
            }
        }
        Ok(())
    }
}
