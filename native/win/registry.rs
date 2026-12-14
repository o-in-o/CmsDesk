//! Values under HKEY_CURRENT_USER, the only registry hive CmsDesk writes to.
use super::wide;
use std::io;

const HKCU: isize = -2_147_483_647;
const RRF_RT_ANY: u32 = 0x0000_ffff;
const RRF_NOEXPAND: u32 = 0x1000_0000;
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_MORE_DATA: i32 = 234;
pub const REG_SZ: u32 = 1;
pub const REG_EXPAND_SZ: u32 = 2;
pub const REG_BINARY: u32 = 3;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        key: isize,
        subkey: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut u8,
        bytes: *mut u32,
    ) -> i32;
    fn RegSetKeyValueW(
        key: isize,
        subkey: *const u16,
        name: *const u16,
        kind: u32,
        data: *const u8,
        bytes: u32,
    ) -> i32;
    fn RegDeleteKeyValueW(key: isize, subkey: *const u16, name: *const u16) -> i32;
}

/// A raw registry value: its type and its bytes as Windows stores them.
pub struct Value {
    pub kind: u32,
    pub data: Vec<u8>,
}

impl Value {
    /// The UTF-16 text of a string value without its terminating nulls.
    pub fn text(&self) -> Option<Vec<u16>> {
        if !matches!(self.kind, REG_SZ | REG_EXPAND_SZ) {
            return None;
        }
        let (pairs, _) = self.data.as_chunks::<2>();
        let mut units: Vec<_> = pairs.iter().copied().map(u16::from_le_bytes).collect();
        while units.last() == Some(&0) {
            units.pop();
        }
        Some(units)
    }
}

/// Reads a value of any type; a missing key or value is `None`.
pub fn user_value(subkey: &str, name: &str) -> io::Result<Option<Value>> {
    let (subkey, name) = (wide(subkey), wide(name));
    let mut data = vec![0u8; 512];
    for _ in 0..4 {
        let mut kind = 0;
        let mut bytes = data.len() as u32;
        let code = unsafe {
            RegGetValueW(
                HKCU,
                subkey.as_ptr(),
                name.as_ptr(),
                RRF_RT_ANY | RRF_NOEXPAND,
                &mut kind,
                data.as_mut_ptr(),
                &mut bytes,
            )
        };
        match code {
            0 => {
                data.truncate(bytes as usize);
                return Ok(Some(Value { kind, data }));
            }
            ERROR_FILE_NOT_FOUND => return Ok(None),
            ERROR_MORE_DATA => data.resize(bytes as usize, 0),
            code => return Err(io::Error::from_raw_os_error(code)),
        }
    }
    Err(io::Error::from_raw_os_error(ERROR_MORE_DATA))
}

/// Writes a REG_SZ value; `text` must end with a null.
pub fn set_user_string(subkey: &str, name: &str, text: &[u16]) -> io::Result<()> {
    debug_assert_eq!(text.last(), Some(&0));
    let code = unsafe {
        RegSetKeyValueW(
            HKCU,
            wide(subkey).as_ptr(),
            wide(name).as_ptr(),
            REG_SZ,
            text.as_ptr().cast(),
            size_of_val(text) as u32,
        )
    };
    status(code)
}

/// Deletes a value; a value that is already missing is not an error.
pub fn delete_user_value(subkey: &str, name: &str) -> io::Result<()> {
    let code = unsafe { RegDeleteKeyValueW(HKCU, wide(subkey).as_ptr(), wide(name).as_ptr()) };
    if code == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        status(code)
    }
}

fn status(code: i32) -> io::Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegDeleteTreeW(key: isize, subkey: *const u16) -> i32;
    }

    #[test]
    fn user_values_round_trip_long_text_and_missing_values() {
        let key = format!(r"Software\CmsDesk-tests-{}", std::process::id());
        assert!(user_value(&key, "missing").unwrap().is_none());
        let text: Vec<u16> = "длинная строка ".repeat(80).encode_utf16().collect();
        let stored: Vec<u16> = text.iter().copied().chain([0]).collect();
        set_user_string(&key, "value", &stored).unwrap();
        let value = user_value(&key, "value").unwrap().unwrap();
        assert_eq!(value.text(), Some(text));
        delete_user_value(&key, "value").unwrap();
        delete_user_value(&key, "value").unwrap();
        assert!(user_value(&key, "value").unwrap().is_none());
        assert_eq!(unsafe { RegDeleteTreeW(HKCU, wide(&key).as_ptr()) }, 0);
        assert_eq!(unsafe { RegDeleteTreeW(HKCU, wide(&key).as_ptr()) }, 2);
    }
}
