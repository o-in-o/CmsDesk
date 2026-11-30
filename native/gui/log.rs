use super::*;

impl Editor {
    pub(super) fn refresh_log(&self) {
        let text = self
            .lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\r\n");
        set_text(self.log, &text);
        send(self.log, EM_SETSEL, usize::MAX, 0);
        send(self.log, 0x00b7, 0, 0);
    }
    pub(super) fn append_log(&mut self, line: String) {
        self.push_log(LogLine {
            text: line,
            error: None,
        });
    }

    pub(super) fn push_log(&mut self, line: LogLine) {
        self.lines.push_back(line);
        while self.lines.len() > 400 {
            self.lines.pop_front();
        }
    }

    pub(super) fn go_to_error(&mut self) -> Result<()> {
        let location = self
            .lines
            .iter()
            .rev()
            .filter_map(|line| line.error.as_ref())
            .find(|location| location.document == Some(self.document) || location.path.is_some())
            .cloned();
        let Some(location) = location else {
            self.status_text(text::NO_ERROR_LOCATION);
            return Ok(());
        };
        if location.document != Some(self.document) && location.path != self.path {
            if !self.allow_replace()? {
                return Ok(());
            }
            self.load(location.path.unwrap())?;
        }
        if self.flow.active {
            self.sync_flow()?;
            self.show_flow(false);
        }
        if self.view.jump_to_line(location.line) {
            unsafe { win::SetFocus(self.source) };
        } else {
            self.status_text(text::NO_ERROR_LOCATION);
        }
        Ok(())
    }
}
