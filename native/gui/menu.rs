use super::job::{SET_RUN_COUNT, SET_RUN_DELAY, SET_RUN_INTERVAL, TOGGLE_UNTIL_STOPPED};
use super::*;
use crate::modules;
use crate::startup;

impl Editor {
    pub(super) fn rebuild_menu(&mut self) -> Result<()> {
        let menu = OwnedMenu::new(false)?;
        let file_menu = menu_group(
            menu.0,
            text::FILE.get(),
            &[
                (text::NEW.get(), NEW),
                (text::OPEN.get(), OPEN),
                (text::SAVE.get(), SAVE),
                (text::SAVE_AS.get(), SAVE_AS),
                (text::EXIT.get(), EXIT),
            ],
        )?;
        let recent = OwnedMenu::new(true)?;
        let inserted = unsafe {
            InsertMenuW(
                file_menu,
                u32::from(SAVE),
                MF_POPUP,
                recent.0 as usize,
                win::wide(text::RECENT.get()).as_ptr(),
            )
        };
        win::require(inserted != 0, "InsertMenuW")?;
        let recent_menu = recent.0;
        std::mem::forget(recent);
        Self::fill_recent_menu(recent_menu, self.recent.paths())?;
        menu_group(
            menu.0,
            text::EDIT.get(),
            &[
                (text::SEARCH.get(), SEARCH),
                (text::FIND_NEXT.get(), FIND_NEXT),
                (text::INSERT_COORDINATES.get(), COORDS),
                (text::INSERT_TEMPLATE.get(), TEMPLATES),
            ],
        )?;
        menu_group(
            menu.0,
            text::WINDOWS.get(),
            &[
                (text::WINDOW_MANAGER.get(), WINDOWS),
                (text::WINDOW_GEOMETRY.get(), GEOMETRY),
                (text::ALWAYS_ON_TOP.get(), TOP),
            ],
        )?;
        menu_group(
            menu.0,
            text::LOG.get(),
            &[
                (text::GO_TO_ERROR.get(), GO_TO_ERROR),
                (text::CLEAR.get(), CLEAR),
                (text::SAVE_LOG.get(), LOG_SAVE),
            ],
        )?;
        let settings_menu = menu_group(
            menu.0,
            text::SETTINGS.get(),
            &[
                (text::INTERFACE_LANGUAGE.get(), INTERFACE_LANGUAGE),
                (text::RECORD_MOVEMENT.get(), RECORD_MOVE),
                (text::RECORD_RELATIVE.get(), RECORD_RELATIVE),
                (text::MINIMIZE_TO_TRAY.get(), MINIMIZE_TO_TRAY),
                (text::START_WITH_WINDOWS.get(), START_WITH_WINDOWS),
                (text::RUN_LAST_AT_STARTUP.get(), RUN_LAST_AT_STARTUP),
                (modules::text::MENU.get(), MODULES),
            ],
        )?;
        for (item, checked) in [
            (MINIMIZE_TO_TRAY, self.tray.enabled),
            (RECORD_MOVE, self.record_move),
            (RECORD_RELATIVE, self.record_relative),
        ] {
            unsafe {
                CheckMenuItem(
                    settings_menu,
                    u32::from(item),
                    if checked { MF_CHECKED } else { 0 },
                )
            };
        }
        Self::show_startup(settings_menu, startup::mode().unwrap_or_default());
        crate::catalog::add_to(menu.0)?;
        let debug_menu = menu_group(
            menu.0,
            text::DEBUG.get(),
            &[(text::STEP.get(), STEP), (text::VARIABLES.get(), VARIABLES)],
        )?;
        menu_group(menu.0, text::HELP.get(), &[(text::ABOUT.get(), ABOUT)])?;
        let old = unsafe { GetMenu(self.hwnd) };
        win::require(unsafe { win::SetMenu(self.hwnd, menu.0) } != 0, "SetMenu")?;
        std::mem::forget(menu);
        self.recent_menu = recent_menu;
        self.debug_menu = debug_menu;
        unsafe {
            if old != 0 {
                DestroyMenu(old);
            }
            DrawMenuBar(self.hwnd);
        }
        Ok(())
    }
    pub(super) fn populate_recent_menu(&self) -> Result<()> {
        let menu = self.recent_menu;
        let count = unsafe { GetMenuItemCount(menu) };
        win::require(count >= 0, "GetMenuItemCount")?;
        for position in (0..count as u32).rev() {
            win::require(
                unsafe { DeleteMenu(menu, position, MF_BYPOSITION) } != 0,
                "DeleteMenu",
            )?;
        }
        Self::fill_recent_menu(menu, self.recent.paths())
    }
    pub(super) fn fill_recent_menu(menu: Handle, paths: &[PathBuf]) -> Result<()> {
        if paths.is_empty() {
            let label = win::wide(text::NO_RECENT.get());
            return win::require(
                unsafe { win::AppendMenuW(menu, MF_GRAYED, 0, label.as_ptr()) } != 0,
                "AppendMenuW",
            );
        }
        for (id, path) in (FIRST_RECENT..=LAST_RECENT).zip(paths) {
            let label = win::wide(&path.to_string_lossy().replace('&', "&&"));
            win::require(
                unsafe { win::AppendMenuW(menu, 0, usize::from(id), label.as_ptr()) } != 0,
                "AppendMenuW",
            )?;
        }
        Ok(())
    }
    pub(super) fn show_run_options(&mut self) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        let options = &mut self.run_options;
        let anchor = win::rect(self.run_options_button, false)?;
        let count = format!("{}…", text::REPEATS.get());
        let count = if options.repeats == 0 {
            count
        } else {
            format!("{count}\t{}", options.repeats)
        };
        let delay = format!("{}…\t{}", text::DELAY.get(), options.delay);
        let interval = format!("{}…\t{}", text::INTERVAL.get(), options.interval);
        let menu = unsafe { win::CreatePopupMenu() };
        win::require(menu != 0, "CreatePopupMenu")?;
        let selected = (|| -> Result<usize> {
            let mut items = vec![
                (SET_RUN_COUNT, count.as_str(), 0),
                (
                    TOGGLE_UNTIL_STOPPED,
                    text::RUN_UNTIL_STOPPED.get(),
                    if options.repeats == 0 { MF_CHECKED } else { 0 },
                ),
                (SET_RUN_DELAY, delay.as_str(), 0),
            ];
            if options.repeats() {
                items.push((SET_RUN_INTERVAL, interval.as_str(), 0));
            }
            for (id, label, flags) in items {
                win::require(
                    unsafe { win::AppendMenuW(menu, flags, id, win::wide(label).as_ptr()) } != 0,
                    "AppendMenuW",
                )?;
            }
            Ok(unsafe {
                TrackPopupMenu(
                    menu,
                    TPM_NONOTIFY | TPM_RETURNCMD,
                    anchor.left,
                    anchor.bottom,
                    0,
                    self.hwnd,
                    ptr::null(),
                )
            } as usize)
        })();
        unsafe { DestroyMenu(menu) };
        let (value, label, min, max) = match selected? {
            TOGGLE_UNTIL_STOPPED => {
                options.repeats = if options.repeats == 0 { 1 } else { 0 };
                self.update_run_options_button();
                return Ok(());
            }
            SET_RUN_COUNT => (&mut options.repeats, text::REPEATS.get(), 1, 999999),
            SET_RUN_DELAY => (&mut options.delay, text::DELAY.get(), 0, 86400),
            SET_RUN_INTERVAL => (&mut options.interval, text::INTERVAL.get(), 0, 86400),
            _ => return Ok(()),
        };
        let prompt = format!("{label} ({min}–{max})");
        let mut draft = (*value).max(min).to_string();
        while let Some(input) = dialog(
            self.hwnd,
            text::RUN_OPTIONS.get(),
            &prompt,
            Input::Text(&draft),
            0,
            None,
        )? {
            if let Ok(number) = input.trim().parse::<u32>()
                && (min..=max).contains(&number)
            {
                *value = number;
                break;
            }
            notice(
                self.hwnd,
                label,
                &text::RUN_VALUE_RANGE.with(format!("{min}–{max}")),
                0x30,
            );
            draft = input;
        }
        self.update_run_options_button();
        Ok(())
    }

    pub(super) fn update_run_options_button(&self) {
        set_text(
            self.run_options_button,
            if self.run_options.is_custom() {
                text::CUSTOM_RUN_OPTIONS.get()
            } else {
                text::RUN_OPTIONS.get()
            },
        );
        unsafe {
            RedrawWindow(self.run_options_button, ptr::null(), 0, RDW_INVALIDATE);
        }
    }
}

struct OwnedMenu(Handle);

impl OwnedMenu {
    pub(super) fn new(popup: bool) -> Result<Self> {
        let handle = unsafe {
            if popup {
                win::CreatePopupMenu()
            } else {
                win::CreateMenu()
            }
        };
        win::require(
            handle != 0,
            if popup {
                "CreatePopupMenu"
            } else {
                "CreateMenu"
            },
        )?;
        Ok(Self(handle))
    }
}

impl Drop for OwnedMenu {
    fn drop(&mut self) {
        unsafe { DestroyMenu(self.0) };
    }
}

fn menu_group(menu: Handle, name: &str, items: &[(&str, u16)]) -> Result<Handle> {
    let sub = OwnedMenu::new(true)?;
    for &(title, id) in items {
        win::require(
            unsafe { win::AppendMenuW(sub.0, 0, usize::from(id), win::wide(title).as_ptr()) } != 0,
            "AppendMenuW",
        )?;
    }
    win::require(
        unsafe { win::AppendMenuW(menu, 0x10, sub.0 as usize, win::wide(name).as_ptr()) } != 0,
        "AppendMenuW",
    )?;
    let handle = sub.0;
    std::mem::forget(sub);
    Ok(handle)
}
