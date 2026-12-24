//! Windows' refusals as errors, and its encoder and decoder of certificate parts over plain buffers.

use std::ffi::c_void;
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Security::Cryptography::{
    CRYPT_ENCODE_OBJECT_FLAGS, CryptDecodeObjectEx, CryptEncodeObjectEx, X509_ASN_ENCODING,
};
use windows::core::{Error, PCSTR, Result};

/// The calling thread's last refusal, or the generic failure when Windows set none.
pub fn last() -> Error {
    let error = Error::from_thread();
    if error.code().is_ok() {
        failed()
    } else {
        error
    }
}

/// Windows' generic failure, for a call that sets no code.
pub fn failed() -> Error {
    Error::from(E_FAIL)
}

/// `value` encoded as Windows' structure `kind`.
#[allow(
    unsafe_code,
    reason = "Encodes a live structure into a buffer of the size asked."
)]
pub fn encode<T>(kind: PCSTR, value: &T) -> Result<Vec<u8>> {
    let (from, plain) = (
        std::ptr::from_ref(value).cast::<c_void>(),
        CRYPT_ENCODE_OBJECT_FLAGS(0),
    );
    let mut len = 0u32;
    // SAFETY: first only the size is asked; then the buffer holds that size. `value` outlives both calls.
    unsafe {
        CryptEncodeObjectEx(
            X509_ASN_ENCODING,
            kind,
            from,
            plain,
            None,
            None,
            &raw mut len,
        )?;
        let mut out = vec![0u8; usize::try_from(len).unwrap_or_default()];
        let to = Some(out.as_mut_ptr().cast::<c_void>());
        CryptEncodeObjectEx(X509_ASN_ENCODING, kind, from, plain, None, to, &raw mut len)?;
        out.truncate(usize::try_from(len).unwrap_or_default());
        Ok(out)
    }
}

/// `bytes` decoded as Windows' structure `kind`, in a buffer aligned for any structure, which holds the structure
/// first and what it points to after it.
#[allow(
    unsafe_code,
    reason = "Decodes into an aligned buffer of the size asked."
)]
pub fn decode(kind: PCSTR, bytes: &[u8]) -> Result<Vec<u64>> {
    let mut len = 0u32;
    // SAFETY: first only the size is asked; then the buffer holds at least that size, aligned for any structure.
    unsafe {
        CryptDecodeObjectEx(X509_ASN_ENCODING, kind, bytes, 0, None, None, &raw mut len)?;
        let words = usize::try_from(len)
            .unwrap_or_default()
            .div_ceil(size_of::<u64>());
        let mut out = vec![0u64; words];
        let to = Some(out.as_mut_ptr().cast::<c_void>());
        CryptDecodeObjectEx(X509_ASN_ENCODING, kind, bytes, 0, None, to, &raw mut len)?;
        Ok(out)
    }
}
