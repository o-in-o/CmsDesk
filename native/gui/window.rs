use super::*;

pub(super) unsafe extern "system" fn main_proc(
    hwnd: Handle,
    message: u32,
    w: usize,
    l: isize,
) -> isize {
    if message == SHOW_ABOUT {
        if unsafe { IsWindowEnabled(hwnd) } != 0 {
            let version = text::ABOUT_VERSION.with(env!("CARGO_PKG_VERSION"));
            let actions = [(1, text::OK.get())];
            if let Err(message) = dialog(
                hwnd,
                text::ABOUT.get(),
                &format!("CmsDesk\n{version}"),
                Input::Notice(&actions),
                0,
                None,
            ) {
                error(hwnd, &message);
            }
        }
        return 0;
    }
    if message == SHOW_VARIABLES {
        if unsafe { IsWindowEnabled(hwnd) } == 0 {
            return 0;
        }
        let variables = EDITOR.with(|editor| {
            editor
                .try_borrow()
                .ok()?
                .as_ref()?
                .job
                .as_ref()
                .filter(|job| job.pause_confirmed && job.deadline.is_none())
                .map(|job| job.variables.clone())
        });
        if let Some(variables) = variables {
            let content = if variables.is_empty() {
                text::NO_VARIABLES.get()
            } else {
                &variables
            };
            if let Err(message) = dialog(
                hwnd,
                text::VARIABLES.get(),
                "",
                Input::ReadOnly(content),
                0,
                None,
            ) {
                error(hwnd, &message);
            }
        }
        return 0;
    }
    if let Some(result) = crate::messages::handle(message, w, l) {
        return result;
    }
    if let Some(result) = editor_view::paint(hwnd, message, w, l) {
        return result;
    }
    if message == 0x24 {
        // MINMAXINFO contains five POINTs. The fourth is ptMinTrackSize.
        let points = unsafe { &mut *(l as *mut [win::Point; 5]) };
        let dpi = unsafe { win::GetDpiForWindow(hwnd) }.max(96) as i32;
        points[3].x = 640 * dpi / 96;
        points[3].y = 390 * dpi / 96;
        return 0;
    }
    if message == 2 {
        tray::remove_icon(hwnd);
        unsafe {
            for (id, _, _) in GLOBAL_HOTKEYS {
                win::UnregisterHotKey(hwnd, i32::from(id));
            }
            win::PostQuitMessage(0);
        }
        return 0;
    }
    let handled = EDITOR.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(e) = state.as_mut() else {
            return false;
        };
        let id = (w & 0xffff) as u16;
        let res = match message {
            WM_SYSCOMMAND if w & 0xfff0 == SC_MINIMIZE && e.tray.enabled => {
                if !e.tray.hide(hwnd) {
                    return false;
                }
                Ok(())
            }
            m if m == e.tray.taskbar_created && m != 0 => {
                e.tray.taskbar_recreated(hwnd);
                Ok(())
            }
            tray::CALLBACK => e
                .tray
                .callback(hwnd, l)
                .and_then(|exit| if exit { e.close() } else { Ok(()) }),
            m if m == e.search.message => {
                match e
                    .search
                    .action(l, e.source, e.job.is_none() && !e.recording)
                {
                    Ok((status, changed)) => {
                        e.status(status);
                        if changed {
                            e.dirty = true;
                            e.caption();
                            e.view.schedule_refresh();
                        }
                        Ok(())
                    }
                    Err(message) => Err(message),
                }
            }
            5 => {
                e.layout();
                Ok(())
            }
            0x111 if id == OUTLINE => {
                if w >> 16 == 1 {
                    e.view.jump_to_selection();
                } else if w >> 16 == 2 {
                    unsafe { win::SetFocus(e.source) };
                }
                Ok(())
            }
            0x02e0 => {
                let r = unsafe { &*(l as *const Rect) };
                position(hwnd, r.left, r.top, r.width(), r.height());
                e.layout();
                Ok(())
            }
            0x111 if id == SOURCE => {
                if w >> 16 == 0x300 && !e.opening {
                    e.dirty = true;
                    e.caption();
                    e.view.schedule_refresh();
                }
                Ok(())
            }
            0x111 => e.controls(id),
            0x004e if e.tabs.is_selection(l) => e.tabs.select(e.hwnd).map(|()| e.layout()),
            remote::tabs::MOVE_PANEL => e.tabs.move_panel(e.hwnd, w as Handle, l).map(|()| {
                let panel = e.tabs.panel();
                if panel != 0 {
                    e.tray.show(e.hwnd);
                    unsafe {
                        if win::IsIconic(e.hwnd) != 0 {
                            win::ShowWindow(e.hwnd, 9);
                        }
                        win::SetForegroundWindow(e.hwnd);
                    }
                    remote::focus(panel);
                }
                e.layout();
            }),
            0x007b if w as Handle == e.source && e.job.is_none() && !e.recording => {
                e.show_command_catalog(l)
            }
            0x113 if w == TICK => {
                e.tick();
                Ok(())
            }
            0x113 if w == MODULE_DOWNLOAD_TICK => e.tick_module_download(),
            0x113 if w == RECOVERY_TICK => {
                e.save_recovery();
                Ok(())
            }
            0x113 if w == REFRESH => {
                if e.flow.active {
                    unsafe { win::KillTimer(hwnd, REFRESH) };
                } else {
                    e.view.refresh();
                }
                Ok(())
            }
            0x312
                if GLOBAL_HOTKEYS
                    .iter()
                    .any(|&(id, _, _)| usize::from(id) == w) =>
            {
                if id == STOP || unsafe { IsWindowEnabled(hwnd) } != 0 {
                    e.controls(id)
                } else {
                    Ok(())
                }
            }
            WM_CLOSE => e.request_close(),
            FINISH_EXIT => e.close(),
            _ => return false,
        };
        if let Err(message) = res {
            e.status(&message);
            error(hwnd, &message);
        }
        true
    });
    if handled {
        0
    } else {
        unsafe { win::DefWindowProcW(hwnd, message, w, l) }
    }
}
pub fn start(path: Option<PathBuf>, args: String, run_last: bool) -> Result<()> {
    win::require(
        unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) } != 0,
        "Rich Edit",
    )?;
    register("CmsDeskEditor", main_proc, 6, 0)?;
    let hwnd = top_window(
        "CmsDeskEditor",
        "CmsDesk",
        0,
        1100,
        670,
        WS_OVERLAPPED | WS_CLIPCHILDREN,
    )?;
    let mut editor = Editor::new(hwnd, args)?;
    if let Err(message) = editor.start_recovery(path.is_none()) {
        editor.status_value(text::DRAFT_ERROR, message);
    }
    editor.caption();
    let unavailable = GLOBAL_HOTKEYS
        .into_iter()
        .filter_map(|(id, key, label)| {
            (unsafe { win::RegisterHotKey(hwnd, i32::from(id), 0x4003, key) } == 0).then_some(label)
        })
        .collect::<Vec<_>>();
    if !unavailable.is_empty() {
        editor.status_value(text::HOTKEY_UNAVAILABLE, unavailable.join(", "));
    }
    if let Some(path) = path {
        match editor.load(path) {
            Ok(()) => editor.start_job(false, true, false)?,
            Err(e) => editor.status(&e),
        }
    }
    editor.start_from_windows(run_last);
    let source = editor.source;
    EDITOR.set(Some(editor));
    unsafe {
        win::ShowWindow(hwnd, 5);
        win::SetFocus(source);
    }
    let mut message = Msg::default();
    loop {
        let result = unsafe { win::GetMessageW(&mut message, 0, 0, 0) };
        if result == 0 {
            break;
        }
        win::require(result > 0, "GetMessageW")?;
        let (tab_panel, panel, search) = EDITOR.with_borrow(|e| {
            e.as_ref().map_or((0, 0, 0), |e| {
                (e.tabs.panel(), e.tabs.input_panel(), e.search.handle)
            })
        });
        if remote::preprocess(panel, &mut message) {
            continue;
        }
        let search_input = remote::has_input(search, message.hwnd);
        if tab_panel == 0
            && message.message == 0x100
            && !remote::has_input(panel, message.hwnd)
            && (remote::has_input(hwnd, message.hwnd) || search_input)
        {
            let key = message.w;
            let ctrl = unsafe { win::GetKeyState(17) } < 0;
            let shift = unsafe { win::GetKeyState(16) } < 0;
            let command = match (key, ctrl, shift) {
                (0x5a, true, false)
                    if unsafe { win::GetKeyState(0x12) } >= 0
                        && EDITOR.with_borrow(|e| {
                            e.as_ref().is_some_and(|e| {
                                if e.flow.active {
                                    message.hwnd == hwnd
                                        || unsafe { IsChild(hwnd, message.hwnd) } != 0
                                } else {
                                    message.hwnd == e.source
                                }
                            })
                        }) =>
                {
                    UNDO
                }
                (0x74, false, false) => RUN,
                (0x74, true, false) => RUN_OPTIONS,
                (0x74, false, true) => STOP,
                (0x79, false, false) => STEP,
                (0x53, true, false) => SAVE,
                (0x53, true, true) => SAVE_AS,
                (0x4f, true, false) => OPEN,
                (0x4e, true, false) => NEW,
                (0x46 | 0x48, true, false) => SEARCH,
                (0x72, false, false) => FIND_NEXT,
                (0x51, true, true) => COORDS,
                _ => 0,
            };
            if command != 0 {
                send(hwnd, 0x111, usize::from(command), 0);
                continue;
            }
        }
        if search_input && unsafe { win::IsDialogMessageW(search, &mut message) } != 0 {
            continue;
        }
        unsafe {
            win::TranslateMessage(&message);
            win::DispatchMessageW(&message);
        }
    }
    EDITOR.take();
    Ok(())
}
