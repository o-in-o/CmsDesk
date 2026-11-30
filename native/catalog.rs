use crate::{
    language::Result,
    localization::Translation,
    win::{self, Handle, Point},
};

#[derive(Clone, Copy)]
pub struct Entry {
    pub label: Translation,
    pub code: Option<&'static str>,
}

struct Group {
    title: Translation,
    commands: &'static [Entry],
    groups: &'static [Group],
}

macro_rules! entries {
    ($($name:expr $(=> $code:literal)?),* $(,)?) => { &[$(entry!($name $(=> $code)?)),*] };
}
macro_rules! entry {
    ($name:expr => $code:literal) => {
        Entry {
            label: $name,
            code: Some($code),
        }
    };
    ($name:expr) => {
        Entry {
            label: $name,
            code: None,
        }
    };
}
macro_rules! group {
    ($title:expr, $entries:expr $(, $groups:expr)?) => {
        Group { title: $title, commands: $entries, groups: group!(@children $($groups)?) }
    };
    (@children $groups:expr) => { $groups };
    (@children) => { &[] };
}
macro_rules! keys {
    ($($key:literal),* $(,)?) => { &[$(Entry { label: Translation::invariant(concat!("#", $key)), code: Some(concat!("KEYPRESS(#", $key, ")")) }),*] };
}
macro_rules! variables {
    ($($name:literal),* $(,)?) => { &[$(Entry { label: Translation::invariant(concat!("$_", $name)), code: Some(concat!("$value = $_", $name)) }),*] };
}

macro_rules! label {
    ($command:literal; $en:literal, $ru:literal, $es:literal, $zh:literal, $hi:literal) => {
        Translation::new(
            concat!($command, " · ", $en),
            concat!($command, " · ", $ru),
            concat!($command, " · ", $es),
            concat!($command, " · ", $zh),
            concat!($command, " · ", $hi),
        )
    };
}

mod data;
use data::ROOT;

const FIRST_ID: u16 = 2000;

pub fn entry(id: u16) -> Option<Entry> {
    fn at(group: &Group, index: &mut usize) -> Option<Entry> {
        for child in group.groups {
            if let Some(entry) = at(child, index) {
                return Some(entry);
            }
        }
        if let Some(entry) = group.commands.get(*index) {
            return Some(*entry);
        }
        *index -= group.commands.len();
        None
    }
    at(&ROOT, &mut usize::from(id.checked_sub(FIRST_ID)?))
}

#[link(name = "user32")]
unsafe extern "system" {
    fn DestroyMenu(menu: Handle) -> i32;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        owner: Handle,
        rect: *const win::Rect,
    ) -> u32;
}

struct Popup(Handle);

impl Drop for Popup {
    fn drop(&mut self) {
        unsafe { DestroyMenu(self.0) };
    }
}

fn build(group: &Group, index: &mut u16) -> Result<Popup> {
    let menu = Popup(unsafe { win::CreatePopupMenu() });
    win::require(menu.0 != 0, "CreatePopupMenu")?;
    for child in group.groups {
        attach(menu.0, child.title.get(), build(child, index)?)?;
    }
    for command in group.commands {
        let flags = if command.code.is_some() { 0 } else { 3 };
        append(menu.0, flags, usize::from(*index), command.label.get())?;
        *index += 1;
    }
    Ok(menu)
}

fn append(menu: Handle, flags: u32, id: usize, title: &str) -> Result<()> {
    win::require(
        unsafe { win::AppendMenuW(menu, flags, id, win::wide(title).as_ptr()) } != 0,
        "AppendMenuW",
    )
}

fn attach(parent: Handle, title: &str, menu: Popup) -> Result<()> {
    append(parent, 0x10, menu.0 as usize, title)?;
    std::mem::forget(menu);
    Ok(())
}

pub fn add_to(menu: Handle) -> Result<()> {
    let mut first = FIRST_ID;
    attach(menu, ROOT.title.get(), build(&ROOT, &mut first)?)
}

pub fn choose(owner: Handle, screen: Point) -> Result<Option<Entry>> {
    let mut first = FIRST_ID;
    let menu = build(&ROOT, &mut first)?;
    let id = unsafe {
        TrackPopupMenu(
            menu.0,
            0x182,
            screen.x,
            screen.y,
            0,
            owner,
            std::ptr::null(),
        )
    };
    Ok(entry(id as u16).filter(|entry| entry.code.is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_every_builtin_and_offers_compilable_examples() {
        let examples: Vec<_> = (FIRST_ID..=u16::MAX)
            .map_while(entry)
            .filter_map(|entry| entry.code.map(|code| (entry.label.get(), code)))
            .collect();
        println!("{} enabled entries in the shared catalogue", examples.len());
        for (label, code) in &examples {
            crate::language::compile(code, std::path::Path::new("catalog.cms"))
                .unwrap_or_else(|error| panic!("{label}: {error}"));
        }
        for command in crate::commands::COMMANDS {
            assert!(
                examples.iter().any(|(_, code)| code
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .any(|word| word == command.name)),
                "{}",
                command.name
            );
        }
        let mut first = FIRST_ID;
        let menu = build(&ROOT, &mut first).unwrap();
        assert_ne!(menu.0, 0);
        assert!(entry(FIRST_ID).is_some());
    }
}
