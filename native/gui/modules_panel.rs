use super::*;
use crate::modules;

impl Editor {
    pub(super) fn show_modules(&mut self) -> Result<()> {
        use modules::{Status, text};
        if self.module_download.is_some() {
            self.status_text(text::DOWNLOADING);
            return Ok(());
        }
        let summary = match modules::status() {
            Status::Missing => text::NOT_INSTALLED,
            Status::Installed => text::INSTALLED,
            Status::Invalid => text::INVALID,
        };
        let url = modules::download_url();
        let mut choices = vec![text::PICK.get().to_owned()];
        let prompt = if url.is_some() {
            choices.insert(0, text::DOWNLOAD.get().to_owned());
            summary.get().to_owned()
        } else {
            format!("{}\r\n{}", summary.get(), text::NO_RELEASE.get())
        };
        let Some(selection) = dialog(
            self.hwnd,
            text::TITLE.get(),
            &prompt,
            Input::Choices(&choices, 0),
            0,
            None,
        )?
        else {
            return Ok(());
        };
        if let Some(url) = url.filter(|_| selection == "0") {
            let (sender, receiver) = mpsc::channel();
            win::require(
                unsafe { win::SetTimer(self.hwnd, MODULE_DOWNLOAD_TICK, 100, ptr::null()) } != 0,
                "SetTimer",
            )?;
            self.module_download = Some(receiver);
            self.status_text(text::DOWNLOADING);
            std::thread::spawn(move || {
                let _ = sender.send(modules::download(&url));
            });
        } else if let Some(path) = file_dialog(self.hwnd, false, None)? {
            modules::install_local(&path)?;
            self.status_text(text::INSTALLED);
        }
        Ok(())
    }

    pub(super) fn tick_module_download(&mut self) -> Result<()> {
        let Some(receiver) = &self.module_download else {
            return Ok(());
        };
        let outcome = match receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return Ok(()),
            Err(error) => Err(error.to_string()),
        };
        unsafe { win::KillTimer(self.hwnd, MODULE_DOWNLOAD_TICK) };
        self.module_download = None;
        outcome.map_err(|error| modules::text::DOWNLOAD_ERROR.with(error))?;
        self.status_text(modules::text::INSTALLED);
        Ok(())
    }

    pub(super) fn choose_language(&mut self) -> Result<()> {
        let names = Locale::ALL.map(|locale| locale.name().to_owned());
        if let Some(index) = dialog(
            self.hwnd,
            text::INTERFACE_LANGUAGE.get().trim_end_matches('…'),
            text::LANGUAGE_PROMPT.get(),
            Input::Choices(&names, localization::current() as usize),
            0,
            None,
        )?
        .and_then(|value| value.parse::<usize>().ok())
            && let Some(&locale) = Locale::ALL.get(index)
        {
            self.apply_language(locale)?;
            localization::save_preference(self.language_preference.as_deref(), locale)
                .map_err(|err| format!("{}\n{err}", text::LANGUAGE_SAVE_ERROR.get()))?;
        }
        Ok(())
    }
    pub(super) fn apply_language(&mut self, locale: Locale) -> Result<()> {
        let previous = localization::current();
        if locale == previous {
            return Ok(());
        }
        localization::set_current(locale);
        if let Err(error) = self.rebuild_menu() {
            localization::set_current(previous);
            return Err(error);
        }
        if let Some(job) = &mut self.job {
            job.sync_locale();
        }
        self.tabs.localize();
        self.view.localize(self.target.0 == 0);
        self.flow.localize();
        for (control, label) in [
            (self.run, text::RUN),
            (self.check, text::CHECK),
            (self.stop, text::STOP),
            (
                self.flow_button,
                if self.flow.active {
                    text::CODE
                } else {
                    text::FLOW
                },
            ),
            (
                self.run_options_button,
                if self.run_options.is_custom() {
                    text::CUSTOM_RUN_OPTIONS
                } else {
                    text::RUN_OPTIONS
                },
            ),
        ] {
            set_text(control, label.get());
        }
        self.refresh_status();
        self.caption();
        self.update_controls();
        self.layout();
        Ok(())
    }
}
