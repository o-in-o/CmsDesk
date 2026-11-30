use super::*;

impl Editor {
    pub(super) fn status(&self, text: &str) {
        self.status_translation.replace(None);
        set_text(self.status, &format!("   {text}"));
    }
    pub(super) fn status_text(&self, message: Translation) {
        self.status_translation.replace(Some((message, None)));
        self.refresh_status();
    }
    pub(super) fn status_value(&self, message: Translation, value: impl std::fmt::Display) {
        self.status_translation
            .replace(Some((message, Some(value.to_string()))));
        self.refresh_status();
    }
    pub(super) fn refresh_status(&self) {
        if let Some((message, value)) = self.status_translation.borrow().as_ref() {
            let message = value.as_ref().map_or_else(
                || std::borrow::Cow::Borrowed(message.get()),
                |value| std::borrow::Cow::Owned(message.with(value)),
            );
            set_text(self.status, &format!("   {message}"));
        }
    }
    pub(super) fn caption(&self) {
        if self.recovery.is_some() {
            let modified = self.is_modified();
            if self.recovery_active.replace(modified) != modified {
                unsafe {
                    if modified {
                        win::SetTimer(self.hwnd, RECOVERY_TICK, 1500, ptr::null());
                    } else {
                        win::KillTimer(self.hwnd, RECOVERY_TICK);
                    }
                }
            }
        }
        let base = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .map(|v| v.to_string_lossy())
            .unwrap_or(text::UNTITLED.get().into());
        let name = if self.title.is_empty() {
            base.as_ref()
        } else {
            self.title.as_str()
        };
        set_text(
            self.hwnd,
            &format!(
                "{}{name} — CmsDesk",
                if self.is_modified() { "* " } else { "" }
            ),
        );
        self.view.set_file(base.as_ref(), self.is_modified());
    }
    pub(super) fn layout(&self) {
        let Ok(r) = win::rect(self.hwnd, true) else {
            return;
        };
        let dpi = unsafe { win::GetDpiForWindow(self.hwnd) }.max(96) as i32;
        let d = |x: i32| x * dpi / 96;
        self.tabs.layout(r.right, r.bottom, d);
        if self.tabs.panel() != 0 {
            return;
        }
        self.view
            .update_fonts(dpi, self.status, &self.toolbar, self.flow.buttons());
        let inset = d(12);
        let gap = d(5);
        let mut x = inset;
        let mut y = d(38);
        let (actions, views) = self.toolbar.split_at(6);
        for group in [actions, views] {
            let width =
                group.iter().map(|(_, w)| d(*w)).sum::<i32>() + gap * (group.len() as i32 - 1);
            if x + width > r.right - inset && x > inset {
                x = inset;
                y += d(39);
            }
            for &(control, width) in group {
                position(control, x, y, d(width), d(30));
                x += d(width) + gap;
            }
            x += d(10) - gap;
        }
        let top = y + d(41);
        let bottom = r.bottom - d(29);
        let room = (bottom - top).max(0);
        let log_h = if self.show_log {
            (room / 5).clamp(d(72), d(142)).min(room / 2)
        } else {
            0
        };
        self.view
            .layout(r.right, top, bottom, log_h, d, self.flow.active);
        self.flow.layout(r.right, top, room - log_h);
        let status_width = if self.flow.active {
            r.right
        } else {
            r.right - d(128)
        };
        position(self.status, 0, bottom + 1, status_width, d(29) - 1);
        // Moving between toolbar rows can expose pixels copied by sibling controls.
        unsafe {
            RedrawWindow(
                self.hwnd,
                ptr::null(),
                0,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
            )
        };
    }
    pub(super) fn is_modified(&self) -> bool {
        self.dirty || self.flow.is_modified()
    }
    pub(super) fn update_controls(&self) {
        let idle = self.job.is_none() && !self.recording;
        self.flow.update_actions(idle);
        let paused = self
            .job
            .as_ref()
            .is_some_and(|job| job.pause_confirmed && job.deadline.is_none());
        unsafe {
            for (id, enabled) in [(STEP, idle || paused), (VARIABLES, paused)] {
                EnableMenuItem(
                    self.debug_menu,
                    u32::from(id),
                    if enabled { 0 } else { MF_GRAYED },
                );
            }
            win::EnableWindow(self.run, i32::from(idle));
            win::EnableWindow(self.run_options_button, i32::from(idle));
            win::EnableWindow(self.check, i32::from(idle));
            win::EnableWindow(self.stop, i32::from(!idle));
            win::EnableWindow(
                self.pause,
                i32::from(
                    self.job
                        .as_ref()
                        .is_some_and(|j| j.stdin.is_some() && j.deadline.is_none()),
                ),
            );
            win::EnableWindow(
                self.record,
                i32::from(self.job.is_none() && !self.flow.active),
            );
            win::EnableWindow(self.flow_button, i32::from(idle));
        }
        set_text(
            self.pause,
            if self.job.as_ref().is_some_and(|j| j.paused) {
                text::RESUME.get()
            } else {
                text::PAUSE.get()
            },
        );
        set_text(
            self.record,
            if self.recording {
                text::FINISH.get()
            } else {
                text::RECORD.get()
            },
        );
        send(self.source, EM_SETREADONLY, usize::from(!idle), 0);
    }
}
