use super::*;

impl Editor {
    pub(super) fn sync_flow(&mut self) -> Result<()> {
        if self.flow.dirty {
            let text = self.flow.source()?;
            self.apply_flow(text)?;
        }
        Ok(())
    }
    pub(super) fn apply_flow(&mut self, text: String) -> Result<()> {
        let previous = edit_text(self.source, MAX_SOURCE)?;
        if previous.lines().ne(text.lines()) {
            self.replace_source(&text);
            self.dirty = true;
        }
        let path = self
            .path
            .as_deref()
            .unwrap_or_else(|| Path::new("script.cms"));
        self.flow.synced(edit_text(self.source, MAX_SOURCE)?, path);
        self.caption();
        Ok(())
    }
    pub(super) fn replace_source(&mut self, text: &str) {
        let wide = win::wide(text);
        self.opening = true;
        send(self.source, EM_STOPGROUPTYPING, 0, 0);
        send(self.source, EM_SETSEL, 0, -1);
        send(self.source, EM_REPLACESEL, 1, wide.as_ptr() as isize);
        send(self.source, EM_SETSEL, 0, 0);
        self.opening = false;
    }
    pub(super) fn undo(&mut self) -> Result<()> {
        if self.flow.active {
            if let Some(source) = self.flow.undo() {
                // A synchronized graph edit has a matching Rich Edit undo entry.
                send(self.source, EM_UNDO, 0, 0);
                if edit_text(self.source, MAX_SOURCE)? != source.as_ref() {
                    self.replace_source(&source);
                }
                self.dirty = edit_text(self.source, MAX_SOURCE)? != self.saved_source;
            }
        } else {
            if send(self.source, EM_UNDO, 0, 0) == 0 {
                return Ok(());
            }
            self.dirty = edit_text(self.source, MAX_SOURCE)? != self.saved_source;
            self.view.schedule_refresh();
        }
        if !self.is_modified() {
            self.clear_recovery();
        }
        self.caption();
        Ok(())
    }
    pub(super) fn toggle_flow(&mut self) -> Result<()> {
        if self.flow.active {
            self.sync_flow()?;
        } else {
            let path = self
                .path
                .as_deref()
                .unwrap_or_else(|| Path::new("script.cms"));
            self.flow.load(edit_text(self.source, MAX_SOURCE)?, path)?;
        }
        self.show_flow(!self.flow.active);
        if !self.flow.active {
            self.view.refresh();
        }
        Ok(())
    }
    pub(super) fn show_flow(&mut self, active: bool) {
        self.flow.active = active;
        set_text(
            self.flow_button,
            if active {
                text::CODE.get()
            } else {
                text::FLOW.get()
            },
        );
        self.layout();
        self.update_controls();
        if active {
            unsafe { win::KillTimer(self.hwnd, REFRESH) };
            self.flow.focus();
        } else {
            unsafe { win::SetFocus(self.source) };
        }
    }
    pub(super) fn insert_command(&mut self, entry: crate::catalog::Entry) -> Result<()> {
        if self.job.is_some() || self.recording {
            return Ok(());
        }
        if self.flow.active {
            self.flow.insert_command(entry)?;
            self.caption();
            Ok(())
        } else if let Some(code) = entry.code {
            crate::templates::insert(self.source, code);
            self.dirty = true;
            self.caption();
            unsafe {
                win::PostMessageW(
                    self.hwnd,
                    0x111,
                    0x0300_0000 | usize::from(SOURCE),
                    self.source,
                );
                win::SetFocus(self.source);
            }
            Ok(())
        } else {
            Ok(())
        }
    }
    pub(super) fn show_command_catalog(&mut self, point: isize) -> Result<()> {
        let at = if point == -1 {
            let rect = win::rect(self.source, false)?;
            win::Point {
                x: rect.left + 12,
                y: rect.top + 12,
            }
        } else {
            win::Point {
                x: point as i16 as i32,
                y: (point >> 16) as i16 as i32,
            }
        };
        if let Some(entry) = crate::catalog::choose(self.hwnd, at)? {
            self.insert_command(entry)?;
        }
        Ok(())
    }
}
