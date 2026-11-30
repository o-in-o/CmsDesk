use super::DEFAULT_PORT;
use crate::language::Result;
use crate::localization::{self, Translation};
use crate::theme;
use crate::ui::{WS_TABSTOP, child, send};
use crate::win::{self, Handle};
use std::{
    fs::{self, File},
    io::Read,
    net::Ipv6Addr,
};

pub(super) struct Settings {
    pub(super) server: String,
    pub(super) port: u16,
    pub(super) user: String,
    pub(super) fit: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            server: String::new(),
            port: DEFAULT_PORT,
            user: String::new(),
            fit: true,
        }
    }
}

impl Settings {
    pub(super) fn load() -> Self {
        let mut settings = Self::default();
        let Some(path) = localization::settings_dir().map(|dir| dir.join("rdp-settings.txt"))
        else {
            return settings;
        };
        let mut data = String::new();
        if !File::open(path)
            .and_then(|file| file.take(4097).read_to_string(&mut data))
            .is_ok_and(|count| count <= 4096)
        {
            return settings;
        }
        for line in data.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "server" => settings.server = value.to_owned(),
                    "port" => settings.port = parse_port(value).unwrap_or(DEFAULT_PORT),
                    "user" => settings.user = value.to_owned(),
                    "fit" => settings.fit = value != "0",
                    _ => (),
                }
            }
        }
        settings
    }

    pub(super) fn save(&self) -> Result<()> {
        let dir = localization::settings_dir().ok_or("LOCALAPPDATA")?;
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let data = format!(
            "server={}\nport={}\nuser={}\nfit={}\n",
            self.server,
            self.port,
            self.user,
            u8::from(self.fit)
        );
        win::save_file(&dir.join("rdp-settings.txt"), data.as_bytes())
    }
}

pub(super) fn parse_port(input: &str) -> Option<u16> {
    input.parse().ok().filter(|&port| port != 0)
}

pub(super) fn server_name(input: &str) -> Option<&str> {
    let address = input.trim();
    let ipv6 = address
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(address);
    if ipv6.parse::<Ipv6Addr>().is_ok() {
        return Some(ipv6);
    }
    (!address.is_empty()
        && address
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
    .then_some(address)
}

pub(super) struct Field {
    pub(super) label: Handle,
    pub(super) input: Handle,
}

impl Field {
    pub(super) fn new(
        parent: Handle,
        label: Translation,
        value: &str,
        limit: usize,
        numeric: bool,
    ) -> Result<Self> {
        let label = child(parent, "STATIC", label.get(), 0x4000, 0)?;
        let input = child(
            parent,
            "EDIT",
            value,
            WS_TABSTOP | 0x00800080 | if numeric { 0x2000 } else { 0 },
            0,
        )?;
        send(input, 0x00c5, limit, 0); // EM_SETLIMITTEXT
        theme::apply_font(label, false);
        theme::field(input, false, true);
        Ok(Self { label, input })
    }
}
