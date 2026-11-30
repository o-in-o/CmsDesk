use super::job::diagnostic_location;
use super::window::main_proc;
use super::*;
use crate::dialogs;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetMenuItemID(menu: Handle, position: i32) -> u32;
    fn GetMenuStringW(menu: Handle, item: u32, output: *mut u16, size: i32, flags: u32) -> i32;
    fn GetMenuState(menu: Handle, item: u32, flags: u32) -> u32;
    fn GetLastActivePopup(hwnd: Handle) -> Handle;
}

unsafe extern "system" fn choose_close_action(hwnd: Handle, _: u32, button: usize, _: u32) {
    let dialog = unsafe { GetLastActivePopup(hwnd) };
    if dialog != hwnd && dialog != 0 && unsafe { win::IsWindowVisible(dialog) } != 0 {
        unsafe { win::KillTimer(hwnd, button) };
        send(dialog, 0x0111, button, 0);
    }
}

#[test]
fn settings_menu_changes_language_in_place_and_saves_choice() {
    thread_local! {
        static PICKER_MATCHES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    unsafe extern "system" fn inspect_picker(hwnd: Handle, _: u32, timer: usize, _: u32) {
        let controls = dialogs::active_controls();
        let Some((dialog, list)) = controls else {
            return;
        };
        let active = localization::current();
        let selected = send(list, 0x0188, 0, 0);
        let options_match = Locale::ALL.iter().enumerate().all(|(index, locale)| {
            let mut label = [0u16; 32];
            let length = send(list, 0x018a, index, 0);
            if !(0..32).contains(&length) {
                return false;
            }
            send(list, 0x0189, index, label.as_mut_ptr() as isize);
            String::from_utf16_lossy(&label[..length as usize]) == locale.name()
        });
        PICKER_MATCHES.set(
            win::title(dialog) == "Interface language"
                && send(list, 0x018b, 0, 0) == Locale::ALL.len() as isize
                && Locale::ALL.get(selected as usize) == Some(&active)
                && options_match,
        );
        unsafe { win::KillTimer(hwnd, timer) };
        if timer == 100 {
            send(list, 0x0186, Locale::Spanish as usize, 0);
            send(dialog, 0x0111, 1, 0);
        } else {
            send(dialog, 0x0111, 2, 0);
        }
    }

    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskLanguageTest", main_proc, 6, 0).unwrap();
    let hwnd = top_window("CmsDeskLanguageTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
    let mut editor = Editor::new(hwnd, String::new()).unwrap();
    let dir = std::env::temp_dir().join(format!("cmsdesk-picker-{}", std::process::id()));
    let preference = dir.join("interface-language.txt");
    editor.language_preference = Some(preference.clone());
    editor.set_source(None, "WAIT(1)");
    send(editor.source, EM_SETSEL, 0, -1);
    send(
        editor.source,
        EM_REPLACESEL,
        1,
        win::wide("WAIT(2)").as_ptr() as isize,
    );
    editor.dirty = true;
    let source = editor.source;
    let run = editor.run;
    EDITOR.set(Some(editor));
    unsafe { win::ShowWindow(hwnd, 5) };
    assert_ne!(
        unsafe { GetMenuState(GetMenu(hwnd), INTERFACE_LANGUAGE.into(), 0) },
        u32::MAX
    );
    assert_ne!(
        unsafe { win::SetTimer(hwnd, 99, 10, inspect_picker as *const _) },
        0
    );
    send(hwnd, 0x0111, INTERFACE_LANGUAGE.into(), 0);
    assert!(!preference.exists());
    assert_eq!(localization::current(), Locale::English);
    assert_ne!(
        unsafe { win::SetTimer(hwnd, 100, 10, inspect_picker as *const _) },
        0
    );
    send(hwnd, 0x0111, INTERFACE_LANGUAGE.into(), 0);
    assert_eq!(localization::current(), Locale::Spanish);
    assert_eq!(std::fs::read_to_string(&preference).unwrap(), "es");
    assert_eq!(edit_text(run, 80).unwrap(), text::RUN.get());
    assert!(edit_text(hwnd, 120).unwrap().starts_with("* "));
    assert!(edit_text(hwnd, 120).unwrap().contains(text::UNTITLED.get()));
    assert_eq!(edit_text(source, 80).unwrap(), "WAIT(2)");
    assert_ne!(send(source, 0x00c6, 0, 0), 0); // EM_CANUNDO
    let mut label = [0u16; 80];
    let length = unsafe {
        GetMenuStringW(
            GetMenu(hwnd),
            4,
            label.as_mut_ptr(),
            label.len() as i32,
            MF_BYPOSITION,
        )
    };
    assert_eq!(
        String::from_utf16_lossy(&label[..length as usize]),
        text::SETTINGS.get()
    );
    unsafe {
        win::KillTimer(hwnd, 99);
        win::DestroyWindow(hwnd);
    }
    EDITOR.take();
    assert!(PICKER_MATCHES.get());
    std::fs::remove_file(preference).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn close_dialog_and_tray_setting_control_window_behavior() {
    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskTrayTest", main_proc, 6, 0).unwrap();
    let hwnd = top_window("CmsDeskTrayTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
    let mut editor = Editor::new(hwnd, String::new()).unwrap();
    let dir = std::env::temp_dir().join(format!("cmsdesk-tray-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let preference = dir.join("minimize-to-tray.txt");
    editor.tray = Tray::new(Some(preference.clone()));
    assert!(editor.tray.enabled);
    assert!(!preference.exists());
    EDITOR.set(Some(editor));
    unsafe { win::ShowWindow(hwnd, 5) };

    let choose = |button| {
        let timer = unsafe { win::SetTimer(hwnd, button, 10, choose_close_action as *const _) };
        assert_eq!(timer, button);
        send(hwnd, WM_CLOSE, 0, 0);
    };
    choose(2);
    assert_ne!(unsafe { win::IsWindowVisible(hwnd) }, 0);
    assert_eq!(unsafe { win::IsIconic(hwnd) }, 0);

    choose(100);
    if unsafe { win::IsWindowVisible(hwnd) } == 0 {
        send(hwnd, tray::CALLBACK, 0, 0x0001_0202);
    } else {
        assert_ne!(unsafe { win::IsIconic(hwnd) }, 0);
        unsafe { win::ShowWindow(hwnd, 9) };
    }
    assert_ne!(unsafe { win::IsWindowVisible(hwnd) }, 0);
    assert_eq!(unsafe { win::IsIconic(hwnd) }, 0);

    send(hwnd, 0x0111, usize::from(MINIMIZE_TO_TRAY), 0);
    assert!(!Tray::new(Some(preference.clone())).enabled);
    let menu_state = unsafe { GetMenuState(GetMenu(hwnd), u32::from(MINIMIZE_TO_TRAY), 0) };
    assert_ne!(menu_state, u32::MAX);
    assert_eq!(menu_state & 8, 0);

    send(hwnd, WM_SYSCOMMAND, SC_MINIMIZE, 0);
    assert_ne!(unsafe { win::IsIconic(hwnd) }, 0);
    send(hwnd, WM_CLOSE, 0, 0);
    assert_eq!(unsafe { win::IsWindow(hwnd) }, 0);
    EDITOR.take();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn editor_menu_inserts_into_code_and_flow() {
    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskCatalogTest", main_proc, 6, 0).unwrap();
    let window = top_window("CmsDeskCatalogTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
    let mut editor = Editor::new(window, String::new()).unwrap();
    let command = |prefix: &str| {
        (2000..=u16::MAX)
            .map_while(|id| crate::catalog::entry(id).map(|entry| (id, entry)))
            .find(|(_, entry)| entry.label.get().starts_with(prefix))
            .unwrap()
            .0
    };
    editor.controls(command("SENDMESSAGE ·")).unwrap();
    assert!(
        edit_text(editor.source, MAX_SOURCE)
            .unwrap()
            .contains("SENDMESSAGE($_HWND_SELF")
    );
    editor.toggle_flow().unwrap();
    editor.controls(command("IF / ELSE ·")).unwrap();
    assert!(editor.flow.source().unwrap().contains("ELSE"));
    editor.toggle_flow().unwrap();
    let source = edit_text(editor.source, MAX_SOURCE).unwrap();
    assert!(source.contains("SENDMESSAGE($_HWND_SELF"));
    assert!(source.contains("END_IF"));
    language::compile(&source, Path::new("catalog-test.cms")).unwrap();
    unsafe { win::DestroyWindow(window) };
}

#[test]
fn editor_recovers_the_draft_written_by_its_timer() {
    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskDraftTest", main_proc, 6, 0).unwrap();
    let hwnd = top_window("CmsDeskDraftTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
    let mut editor = Editor::new(hwnd, String::new()).unwrap();
    let dir = std::env::temp_dir().join(format!("cmsdesk-draft-editor-{}", std::process::id()));
    editor.recovery = Some(recovery::Recovery::open(&dir, false).unwrap().0);
    let source = editor.source;
    EDITOR.set(Some(editor));
    send(
        source,
        EM_REPLACESEL,
        1,
        win::wide("PRINT(\"draft\")").as_ptr() as isize,
    );
    assert!(EDITOR.with_borrow(|editor| editor.as_ref().unwrap().recovery_active.get()));
    send(hwnd, 0x113, RECOVERY_TICK, 0);
    EDITOR.take();
    unsafe { win::DestroyWindow(hwnd) };

    let (mut slot, draft) = recovery::Recovery::open(&dir, true).unwrap();
    assert_eq!(draft.unwrap().source, "PRINT(\"draft\")");
    slot.clear().unwrap();
    drop(slot);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn last_error_selects_the_line_in_the_current_draft() {
    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskDiagnosticTest", main_proc, 6, 0).unwrap();
    let window = top_window("CmsDeskDiagnosticTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
    let mut editor = Editor::new(window, String::new()).unwrap();
    editor.set_source(None, "PRINT(1)\nBAD()\nPRINT(3)");
    let message = r"D:\scripts (demo)\script.cms(2): Unknown command: BAD";
    let (path, line) = diagnostic_location(message).unwrap();
    assert_eq!(path, Path::new(r"D:\scripts (demo)\script.cms"));
    editor.push_log(LogLine {
        text: message.into(),
        error: Some(ErrorLocation {
            path: None,
            document: Some(editor.document),
            line,
        }),
    });
    editor.controls(GO_TO_ERROR).unwrap();
    let mut selection = [0i32; 2];
    send(editor.source, 0x0434, 0, selection.as_mut_ptr() as isize);
    let start = send(editor.source, 0x00bb, 1, 0) as i32;
    assert_eq!(selection, [start, start + 5]);
    editor.set_source(None, "PRINT(1)\nPRINT(2)");
    editor.controls(GO_TO_ERROR).unwrap();
    assert!(
        edit_text(editor.status, MAX_SOURCE)
            .unwrap()
            .contains(text::NO_ERROR_LOCATION.get())
    );
    unsafe { win::DestroyWindow(window) };
}

#[test]
fn recent_menu_reopens_scripts_and_remembers_order() {
    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskRecentTest", main_proc, 6, 0).unwrap();
    let window = top_window("CmsDeskRecentTest", "", 0, 1000, 600, WS_OVERLAPPED).unwrap();
    let mut editor = Editor::new(window, String::new()).unwrap();
    let dir = std::env::temp_dir().join(format!("cmsdesk-recent-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let history = dir.join("history.txt");
    let first = dir.join("А & Б.cms");
    let second = dir.join("second.cms");
    std::fs::write(&first, "HALT").unwrap();
    std::fs::write(&second, "WAITMS(1)").unwrap();
    editor.recent = RecentFiles::new(Some(history.clone()));
    let mut other = RecentFiles::new(Some(history.clone()));

    editor.load(first.clone()).unwrap();
    other.record(&second);
    assert_eq!(other.paths(), &[second.clone(), first.clone()]);
    editor.load(second.clone()).unwrap();
    assert_eq!(unsafe { GetMenuItemCount(editor.recent_menu) }, 2);
    let id = unsafe { GetMenuItemID(editor.recent_menu, 1) };
    let mut label = vec![0; 32_768];
    let len = unsafe { GetMenuStringW(editor.recent_menu, id, label.as_mut_ptr(), 32_768, 0) };
    assert_eq!(
        String::from_utf16_lossy(&label[..len as usize]),
        first.to_string_lossy().replace('&', "&&")
    );
    editor.controls(u16::try_from(id).unwrap()).unwrap();
    assert_eq!(editor.path.as_ref(), Some(&first));
    assert_eq!(edit_text(editor.source, MAX_SOURCE).unwrap(), "HALT");
    let reopened = RecentFiles::new(Some(history));
    assert_eq!(reopened.paths(), &[first.clone(), second.clone()]);

    std::fs::remove_file(&second).unwrap();
    assert!(editor.controls(FIRST_RECENT + 1).is_err());
    assert_eq!(editor.path.as_ref(), Some(&first));
    assert_eq!(editor.recent.paths(), reopened.paths());
    unsafe { win::DestroyWindow(window) };
    std::fs::remove_dir_all(dir).unwrap();
}
