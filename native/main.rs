#![cfg_attr(not(test), windows_subsystem = "windows")]
mod catalog;
mod commands;
mod desktop;
mod gui;
mod http;
mod image;
mod language;
mod messages;
mod protocol;
mod recorder;
mod screen;
mod templates;
#[cfg(test)]
mod tests;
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
        Some("--version" | "--license") => {
            win::activate_console();
            if arg.as_deref().is_some_and(|s| s == "--license") {
                print!("{}", include_str!("../LICENSE"));
            } else {
                println!("CmsDesk {}", env!("CARGO_PKG_VERSION"));
            }
        }
        Some("--worker") => {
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
            win::activate_console();
            match args
                .next()
                .map(PathBuf::from)
                .ok_or_else(|| "Укажите файл сценария.".into())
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
            let path = arg.map(PathBuf::from);
            let args = args
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(";");
            if let Err(e) = gui::start(path, args) {
                win::box_message(0, &e, "CmsDesk", 0x10);
                std::process::exit(1);
            }
        }
    }
}
