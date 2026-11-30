use super::*;

impl Editor {
    pub(super) fn set_source(&mut self, path: Option<PathBuf>, text: &str) {
        self.clear_recovery();
        let text = self.flow.reset(text);
        self.show_flow(false);
        self.opening = true;
        set_text(self.source, text);
        send(self.source, EM_EMPTYUNDOBUFFER, 0, 0);
        self.saved_source = edit_text(self.source, MAX_SOURCE).unwrap_or_else(|_| text.into());
        self.path = path;
        self.document += 1;
        self.dirty = false;
        self.title.clear();
        self.opening = false;
        self.caption();
        self.view.refresh();
    }
    pub(super) fn load(&mut self, path: PathBuf) -> Result<()> {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let text = language::read_text(&path)?;
        self.recent.record(&path);
        self.set_source(Some(path), &text);
        self.populate_recent_menu()?;
        Ok(())
    }
    pub(super) fn save(&mut self, as_copy: bool) -> Result<bool> {
        self.sync_flow()?;
        let path = if as_copy || self.path.is_none() {
            file_dialog(self.hwnd, true, self.path.as_deref())?
        } else {
            self.path.clone()
        };
        let Some(path) = path else {
            return Ok(false);
        };
        let source = edit_text(self.source, MAX_SOURCE)?;
        let text = self.flow.source_for_save(source.clone())?;
        win::save_file(&path, text.as_bytes())?;
        self.path = Some(path);
        self.saved_source = source;
        self.dirty = false;
        self.flow.mark_saved();
        self.clear_recovery();
        self.caption();
        self.status_text(text::SCRIPT_SAVED);
        Ok(true)
    }
    pub(super) fn save_recovery(&mut self) {
        if !self.is_modified() {
            self.clear_recovery();
            return;
        }
        if let Some(recovery) = &mut self.recovery {
            let result = edit_text(self.source, MAX_SOURCE).and_then(|source| {
                let source = self.flow.source_for_save(source)?;
                recovery.write(self.path.as_deref(), &source)
            });
            if let Err(message) = result {
                self.status_value(text::DRAFT_ERROR, message);
            }
        }
    }

    pub(super) fn clear_recovery(&mut self) {
        if let Some(recovery) = &mut self.recovery
            && let Err(message) = recovery.clear()
        {
            self.status_value(text::DRAFT_ERROR, message);
        }
    }

    pub(super) fn start_recovery(&mut self, offer: bool) -> Result<()> {
        let Some(dir) = localization::settings_dir() else {
            return Ok(());
        };
        let dir = dir.join("recovery");
        let (mut slot, draft) = recovery::Recovery::open(&dir, offer)?;
        if let Some(draft) = draft {
            let actions = [
                (6, text::YES.get()),
                (7, text::NO.get()),
                (2, text::CANCEL.get()),
            ];
            let name = draft
                .path
                .as_deref()
                .map_or_else(|| text::UNTITLED.get().into(), Path::to_string_lossy);
            match dialog(
                self.hwnd,
                "CmsDesk",
                &text::RECOVER_DRAFT.with(name),
                Input::Notice(&actions),
                0,
                None,
            )?
            .as_deref()
            {
                Some("6") => {
                    self.set_source(draft.path, &draft.source);
                    self.dirty = true;
                }
                Some("7") => slot.clear()?,
                _ => {
                    slot = recovery::Recovery::open(&dir, false)?.0;
                }
            }
        }
        self.recovery = Some(slot);
        Ok(())
    }
    pub(super) fn allow_replace(&mut self) -> Result<bool> {
        if self.job.is_some() || self.recording {
            return Ok(false);
        }
        if !self.is_modified() {
            return Ok(true);
        }
        let actions = [
            (6, text::YES.get()),
            (7, text::NO.get()),
            (2, text::CANCEL.get()),
        ];
        unsafe { MessageBeep(0x20) };
        match dialog(
            self.hwnd,
            "CmsDesk",
            text::SAVE_CHANGES.get(),
            Input::Notice(&actions),
            0,
            None,
        )?
        .as_deref()
        {
            Some("6") => self.save(false),
            Some("7") => Ok(true),
            _ => Ok(false),
        }
    }
}
