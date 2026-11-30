use super::activex;
use super::settings::{parse_port, server_name};
use super::*;

pub(super) enum Session {
    Connecting(activex::Client),
    Connected(activex::Client),
}

impl Session {
    pub(super) fn client(&self) -> &activex::Client {
        match self {
            Self::Connecting(client) | Self::Connected(client) => client,
        }
    }

    pub(super) fn connected(&self) -> bool {
        matches!(self, Self::Connected(_))
    }

    pub(super) fn connecting(&self) -> bool {
        matches!(self, Self::Connecting(_))
    }
}

impl Panel {
    pub(super) fn display_target(&self) -> Option<(i32, i32)> {
        let (width, height) = if self.fullscreen {
            let monitor = monitor_info(self.window)?.bounds;
            (monitor.width(), monitor.height())
        } else {
            self.viewport_size()
        };
        if width < 200
            || height < 200
            || !self.fit_enabled()
            || !matches!(self.session, Some(Session::Connected(_)))
        {
            return None;
        }
        let size = activex::desktop_size(width, height);
        (self.last_display_size != Some(size)).then_some(size)
    }

    pub(super) fn queue_display_resize(&self) {
        if self.display_target().is_some() {
            // Replace the timer while the user is still dragging the window edge.
            unsafe { win::SetTimer(self.window, DISPLAY_TIMER, 220, std::ptr::null()) };
        }
    }

    pub(super) fn sync_display(&mut self) {
        unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
        if let Some(size) = self.display_target()
            && let Some(Session::Connected(client)) = &self.session
        {
            self.last_display_size = Some(size);
            self.status_text(if client.resize_desktop(size).is_ok() {
                copy::CONNECTED
            } else {
                copy::RESIZE_FAILED
            });
        }
    }

    pub(super) fn change_fit(&mut self) -> Result<()> {
        if let Some(Session::Connected(client)) = &self.session {
            let fit = self.fit_enabled();
            if let Err(error) = client.set_smart_sizing(fit) {
                send(self.fit, BM_SETCHECK, usize::from(!fit), 0);
                return Err(copy::FIT_FAILED.with(error));
            }
            if fit {
                self.last_display_size = None;
                self.queue_display_resize();
            } else {
                unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
            }
            self.status_text(copy::CONNECTED);
        }
        Ok(())
    }

    pub(super) fn settings(&self) -> Result<Settings> {
        let server = edit_text(self.server.input, 255)?;
        let server = if server.trim().is_empty() {
            ""
        } else {
            server_name(&server).ok_or(copy::INVALID_SERVER.get())?
        };
        let port = parse_port(&edit_text(self.port.input, 5)?).ok_or(copy::INVALID_PORT.get())?;
        let user = edit_text(self.user.input, 256)?;
        if user.contains(['\r', '\n', '\0']) {
            return Err(copy::USER.get().into());
        }
        Ok(Settings {
            server: server.to_owned(),
            port,
            user,
            fit: self.fit_enabled(),
        })
    }

    pub(super) fn connect(&mut self) -> Result<()> {
        if self.session.is_some() {
            return Ok(());
        }
        let settings = self.settings()?;
        if settings.server.is_empty() {
            unsafe { win::SetFocus(self.server.input) };
            return Err(copy::INVALID_SERVER.get().into());
        }
        self.generation = next_generation();
        let (width, height) = self.viewport_size();
        let client = (|| {
            let client = activex::Client::new(self.window, self.generation)?;
            self.place_desktop(client.window());
            client.configure(
                &settings.server,
                settings.port,
                &settings.user,
                settings.fit,
                (width, height),
            )?;
            client.connect()?;
            Ok::<_, String>(client)
        })()
        .map_err(|error| copy::FAILED.with(error))?;
        self.last_display_size = Some(activex::desktop_size(width, height));
        self.session = Some(Session::Connecting(client));
        self.update_controls();
        unsafe { win::SetFocus(self.disconnect) };
        self.status_text(copy::CONNECTING);
        Ok(())
    }

    pub(super) fn disconnect(&mut self) {
        unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
        self.fullscreen = false;
        if let Some(session) = self.session.take() {
            session.client().disconnect();
            drop(session);
        }
        self.reset_modifiers();
        self.update_controls();
        self.status_text(copy::DISCONNECTED);
    }

    pub(super) fn event(&mut self, generation: usize, packet: isize) {
        if generation != self.generation {
            return;
        }
        let event = (packet as u64 >> 32) as i32;
        let code = packet as u32;
        let Some(session) = self.session.take() else {
            return;
        };
        match (event, session) {
            (activex::LOGIN_COMPLETE, Session::Connecting(client)) => {
                self.session = Some(Session::Connected(client));
                self.status_text(copy::CONNECTED);
                self.queue_display_resize();
            }
            (activex::DISCONNECTED | activex::FATAL_ERROR, session) => {
                unsafe { win::KillTimer(self.window, DISPLAY_TIMER) };
                self.fullscreen = false;
                let message = if event == activex::DISCONNECTED {
                    session.client().disconnect_message(code)
                } else {
                    None
                };
                let status =
                    message.unwrap_or_else(|| copy::FAILED.with(format_args!("0x{code:X}")));
                drop(session);
                self.reset_modifiers();
                self.status(&status);
            }
            (activex::ENTER_FULLSCREEN | activex::LEAVE_FULLSCREEN, Session::Connected(client)) => {
                self.fullscreen = event == activex::ENTER_FULLSCREEN;
                self.reset_modifiers();
                if !self.fullscreen {
                    self.place_desktop(client.window());
                }
                self.session = Some(Session::Connected(client));
                self.queue_display_resize();
            }
            (_, session) => self.session = Some(session),
        }
        self.update_controls();
    }
}

pub(super) fn next_generation() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static GENERATION: AtomicUsize = AtomicUsize::new(1);
    GENERATION.fetch_add(1, Ordering::Relaxed)
}
