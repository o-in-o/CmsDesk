use super::activex;
use crate::language::Result;

#[derive(Clone, Copy)]
pub(super) struct Key {
    pub(super) label: &'static str,
    pub(super) scan: u8,
    pub(super) extended: bool,
    pub(super) width: i32,
}

impl Key {
    const fn new(label: &'static str, scan: u8, width: i32) -> Self {
        Self {
            label,
            scan,
            extended: false,
            width,
        }
    }

    pub(super) const fn extended(label: &'static str, scan: u8, width: i32) -> Self {
        Self {
            extended: true,
            ..Self::new(label, scan, width)
        }
    }

    pub(super) fn lparam(self, release: bool, alt_down: bool) -> i32 {
        (1 | (u32::from(self.scan) << 16)
            | (u32::from(self.extended) << 24)
            | (u32::from(alt_down) << 29)
            | if release { 0xc000_0000 } else { 0 }) as i32
    }
}

pub(super) const MODIFIERS: [Key; 3] = [
    Key::new("Ctrl", 0x1d, 52),
    Key::new("Alt", 0x38, 48),
    Key::new("Shift", 0x2a, 57),
];
pub(super) const KEYS: [Key; 13] = [
    Key::new("Esc", 0x01, 37),
    Key::new("Tab", 0x0f, 39),
    Key::new("Enter", 0x1c, 50),
    Key::new("⌫", 0x0e, 37),
    Key::extended("Del", 0x53, 37),
    Key::extended("←", 0x4b, 32),
    Key::extended("↑", 0x48, 32),
    Key::extended("↓", 0x50, 32),
    Key::extended("→", 0x4d, 32),
    Key::new("␣", 0x39, 37),
    Key::new("A", 0x1e, 30),
    Key::new("C", 0x2e, 30),
    Key::new("V", 0x2f, 30),
];

pub(super) struct Keystrokes {
    pub(super) releases: [i16; 8],
    pub(super) data: [i32; 8],
    pub(super) count: usize,
}

impl Keystrokes {
    pub(super) fn new(modifiers: [bool; 3], key: Key) -> Self {
        let mut sequence = Self {
            releases: [0; 8],
            data: [0; 8],
            count: 0,
        };
        let mut alt_down = false;
        for (index, modifier) in MODIFIERS.into_iter().enumerate() {
            if modifiers[index] {
                sequence.push(modifier, false, alt_down);
                alt_down |= index == 1;
            }
        }
        sequence.push(key, false, alt_down);
        sequence.push(key, true, alt_down);
        for (index, modifier) in MODIFIERS.into_iter().enumerate().rev() {
            if modifiers[index] {
                sequence.push(modifier, true, alt_down);
                alt_down &= index != 1;
            }
        }
        sequence
    }

    pub(super) fn push(&mut self, key: Key, release: bool, alt_down: bool) {
        self.releases[self.count] = if release { -1 } else { 0 };
        self.data[self.count] = key.lparam(release, alt_down);
        self.count += 1;
    }

    pub(super) fn send(&mut self, client: &activex::Client) -> Result<()> {
        client.send_keys(
            &mut self.releases[..self.count],
            &mut self.data[..self.count],
        )
    }
}
