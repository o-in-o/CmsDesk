use super::*;

pub fn decode_1251(bytes: &[u8]) -> Result<String> {
    let mut decoded = vec![0u16; bytes.len()];
    let n = unsafe {
        MultiByteToWideChar(
            1251,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            decoded.as_mut_ptr(),
            decoded.len() as i32,
        )
    };
    require(n > 0, "UTF-8 / Windows-1251")?;
    Ok(String::from_utf16_lossy(&decoded[..n as usize]))
}
