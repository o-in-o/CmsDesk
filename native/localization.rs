use crate::{language::Result, win};
use std::{
    fmt::Display,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(usize)]
pub enum Locale {
    #[default]
    English,
    Chinese,
    Hindi,
    Spanish,
    Russian,
}

#[cfg(not(test))]
static CURRENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
thread_local! { static CURRENT: std::cell::Cell<Locale> = const { std::cell::Cell::new(Locale::English) }; }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_preference_defaults_to_english_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("cmsdesk-language-{}", std::process::id()));
        let path = dir.join("interface-language.txt");
        assert_eq!(read_preference(&path), Locale::English);
        for locale in Locale::ALL.into_iter().chain([Locale::English]) {
            write_preference(&path, locale).unwrap();
            assert_eq!(read_preference(&path), locale);
        }
        for invalid in [
            b"unknown".as_slice(),
            b"\xff",
            b"ru                                ",
        ] {
            fs::write(&path, invalid).unwrap();
            assert_eq!(read_preference(&path), Locale::English);
        }
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

impl Locale {
    pub const ALL: [Self; 5] = [
        Self::English,
        Self::Chinese,
        Self::Hindi,
        Self::Spanish,
        Self::Russian,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
            Self::Spanish => "es",
            Self::Chinese => "zh-Hans",
            Self::Hindi => "hi",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Russian => "Русский",
            Self::Spanish => "Español",
            Self::Chinese => "简体中文",
            Self::Hindi => "हिन्दी",
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|locale| locale.code() == code)
            .unwrap_or_default()
    }
}

pub fn settings_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("CmsDesk"))
}

pub fn preference_path() -> Option<PathBuf> {
    Some(settings_dir()?.join("interface-language.txt"))
}

pub fn preferred() -> Locale {
    preference_path().map_or(Locale::default(), |path| read_preference(&path))
}

fn read_preference(path: &Path) -> Locale {
    let mut code = String::new();
    if File::open(path)
        .and_then(|file| file.take(32).read_to_string(&mut code))
        .is_ok_and(|bytes| bytes < 32)
    {
        Locale::from_code(code.trim())
    } else {
        Locale::default()
    }
}

pub fn save_preference(path: Option<&Path>, locale: Locale) -> Result<()> {
    let path = path.ok_or_else(|| "LOCALAPPDATA".to_owned())?;
    if read_preference(path) == locale {
        return Ok(());
    }
    write_preference(path, locale)
}

fn write_preference(path: &Path, locale: Locale) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    }
    win::save_file(path, locale.code().as_bytes())
}

pub fn set_current(locale: Locale) {
    #[cfg(not(test))]
    CURRENT.store(locale as usize, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    CURRENT.set(locale);
}

pub fn current() -> Locale {
    #[cfg(not(test))]
    return Locale::ALL[CURRENT.load(std::sync::atomic::Ordering::Relaxed)];
    #[cfg(test)]
    CURRENT.get()
}

#[derive(Clone, Copy)]
pub struct Translation {
    en: &'static str,
    ru: &'static str,
    es: &'static str,
    zh: &'static str,
    hi: &'static str,
}

impl Translation {
    pub const fn new(
        en: &'static str,
        ru: &'static str,
        es: &'static str,
        zh: &'static str,
        hi: &'static str,
    ) -> Self {
        Self { en, ru, es, zh, hi }
    }

    pub const fn invariant(text: &'static str) -> Self {
        Self::new(text, text, text, text, text)
    }

    pub fn get(self) -> &'static str {
        self.for_locale(current())
    }

    pub const fn for_locale(self, locale: Locale) -> &'static str {
        match locale {
            Locale::English => self.en,
            Locale::Russian => self.ru,
            Locale::Spanish => self.es,
            Locale::Chinese => self.zh,
            Locale::Hindi => self.hi,
        }
    }

    pub fn with(self, value: impl Display) -> String {
        self.get().replace("{value}", &value.to_string())
    }
}
pub mod text;
