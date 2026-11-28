//! Local secret encryption using Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`).

use std::slice;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

/// Encrypts `plain` bytes for the current Windows user without showing any UI prompt.
pub fn protect_bytes(plain: &[u8]) -> windows::core::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptProtectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )?;
    }

    let result = unsafe { slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        let _ = LocalFree(HLOCAL(output.pbData as *mut _));
    }
    Ok(result)
}

/// Decrypts DPAPI-protected bytes back to plaintext for the current Windows user.
pub fn unprotect_bytes(cipher: &[u8]) -> windows::core::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )?;
    }

    let result = unsafe { slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        let _ = LocalFree(HLOCAL(output.pbData as *mut _));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_round_trip() {
        let secret = b"luixiang-local-dpapi-test-secret";
        let protected = protect_bytes(secret).expect("CryptProtectData should succeed");
        assert_ne!(protected.as_slice(), secret);
        let recovered = unprotect_bytes(&protected).expect("CryptUnprotectData should succeed");
        assert_eq!(recovered.as_slice(), secret);
    }
}
