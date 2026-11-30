use super::*;

pub fn md5(bytes: &[u8]) -> Result<String> {
    hash::<16>("MD5", bytes)
}

pub fn sha256(bytes: &[u8]) -> Result<String> {
    hash::<32>("SHA256", bytes)
}

fn hash<const N: usize>(name: &str, bytes: &[u8]) -> Result<String> {
    let mut algorithm = 0;
    let status =
        unsafe { BCryptOpenAlgorithmProvider(&mut algorithm, wide(name).as_ptr(), ptr::null(), 0) };
    if status < 0 {
        return Err(format!("BCrypt {name}: {status:#x}"));
    }
    let mut hash = [0; N];
    let status = unsafe {
        let s = super::BCryptHash(
            algorithm,
            ptr::null(),
            0,
            bytes.as_ptr(),
            bytes.len() as u32,
            hash.as_mut_ptr(),
            N as u32,
        );
        super::BCryptCloseAlgorithmProvider(algorithm, 0);
        s
    };
    if status < 0 {
        return Err(format!("BCryptHash: {status:#x}"));
    }
    Ok(hash.iter().map(|x| format!("{x:02X}")).collect())
}
