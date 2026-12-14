#![cfg_attr(not(test), windows_subsystem = "windows")]
use crate::localization::text;
mod catalog;
mod commands;
mod desktop;
mod dialogs;
mod flow_layout;
mod gui;
mod http;
mod image;
mod language;
mod localization;
mod messages;
mod modules;
mod protocol;
mod recorder;
mod screen;
mod startup;
mod templates;
#[cfg(test)]
mod tests;
mod theme;
mod ui;
mod vm;
mod win;

use std::{io, path::PathBuf};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let arg = args.next();
    unsafe {
        win::SetProcessDpiAwarenessContext(-4);
    }
    match arg.as_deref().and_then(|s| s.to_str()) {
        Some(startup::WINDOWS_STARTUP) => {
            localization::set_current(localization::preferred());
            let run_last = args.next().is_some_and(|arg| arg == startup::RUN_LAST);
            if let Err(e) = gui::start(None, String::new(), run_last) {
                dialogs::error(0, &e);
                std::process::exit(1);
            }
        }
        Some("--rdp") => {
            localization::set_current(localization::preferred());
            if let Err(e) = gui::remote::start() {
                dialogs::error(0, &e);
                std::process::exit(1);
            }
        }
        Some("--version" | "--license") => {
            win::activate_console();
            if arg.as_deref().is_some_and(|s| s == "--license") {
                print!("{}", include_str!("../LICENSE"));
            } else {
                println!("CmsDesk {}", env!("CARGO_PKG_VERSION"));
            }
        }
        Some("--worker") => {
            localization::set_current(
                args.next()
                    .and_then(|code| code.into_string().ok())
                    .map_or_else(localization::preferred, |code| {
                        localization::Locale::from_code(&code)
                    }),
            );
            if let Err(e) = protocol::worker() {
                let _ = protocol::notice(io::stdout(), "error", &e);
                std::process::exit(1);
            }
        }
        Some("--commands") => {
            win::activate_console();
            use io::Write;
            let mut out = io::stdout().lock();
            for c in commands::COMMANDS {
                let _ = writeln!(out, "{}", c.name);
            }
        }
        Some("--check") => {
            localization::set_current(localization::preferred());
            win::activate_console();
            match args
                .next()
                .map(PathBuf::from)
                .ok_or_else(|| text::CHOOSE_SCRIPT_FILE.get().into())
                .and_then(|path| language::compile(&language::read_text(&path)?, &path))
            {
                Ok(script) => println!("OK ({})", script.code.len()),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            localization::set_current(localization::preferred());
            let path = arg.map(PathBuf::from);
            let args = args
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(";");
            if let Err(e) = gui::start(path, args, false) {
                dialogs::error(0, &e);
                std::process::exit(1);
            }
        }
    }
}
