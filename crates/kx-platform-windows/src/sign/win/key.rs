//! The key of one run: RSA in Microsoft's software key store, with no name, so Windows never stores it, and a policy
//! that lets nothing read it out. Dropping it destroys it.

use super::super::table::KeyTable;
use windows::Win32::Security::Cryptography::{
    BCRYPT_RSA_ALGORITHM, CERT_KEY_SPEC, MS_KEY_STORAGE_PROVIDER, NCRYPT_ALLOW_SIGNING_FLAG,
    NCRYPT_EXPORT_POLICY_PROPERTY, NCRYPT_FLAGS, NCRYPT_HANDLE, NCRYPT_KEY_HANDLE,
    NCRYPT_KEY_USAGE_PROPERTY, NCRYPT_LENGTH_PROPERTY, NCRYPT_PROV_HANDLE, NCRYPT_SILENT_FLAG,
    NCryptCreatePersistedKey, NCryptFinalizeKey, NCryptFreeObject, NCryptOpenStorageProvider,
    NCryptSetProperty,
};
use windows::core::{PCWSTR, Result};

/// The export policy that allows no export at all.
const NO_EXPORT: u32 = 0;

/// A key made for one run; nothing of it was ever stored, and dropping it destroys it.
#[derive(Debug)]
pub struct Key {
    provider: NCRYPT_PROV_HANDLE,
    key: NCRYPT_KEY_HANDLE,
}

impl Key {
    /// A new key of the table's size that may only sign.
    ///
    /// # Errors
    /// Windows' refusal; whatever was made is freed.
    #[allow(
        unsafe_code,
        reason = "Opens the key store and makes one key with no name."
    )]
    pub fn new(t: &KeyTable) -> Result<Self> {
        let mut made = Self {
            provider: NCRYPT_PROV_HANDLE::default(),
            key: NCRYPT_KEY_HANDLE::default(),
        };
        // SAFETY: both handles are written by Windows and freed by `Drop`, also on an error below.
        unsafe {
            NCryptOpenStorageProvider(&raw mut made.provider, MS_KEY_STORAGE_PROVIDER, 0)?;
            let (no_name, plain) = (PCWSTR::null(), CERT_KEY_SPEC(0));
            let key = &raw mut made.key;
            NCryptCreatePersistedKey(
                made.provider,
                key,
                BCRYPT_RSA_ALGORITHM,
                no_name,
                plain,
                NCRYPT_FLAGS(0),
            )?;
        }
        made.set(NCRYPT_LENGTH_PROPERTY, t.bits)?;
        made.set(NCRYPT_EXPORT_POLICY_PROPERTY, NO_EXPORT)?;
        made.set(NCRYPT_KEY_USAGE_PROPERTY, NCRYPT_ALLOW_SIGNING_FLAG)?;
        // SAFETY: the key is ours and not finalized yet.
        unsafe { NCryptFinalizeKey(made.key, NCRYPT_SILENT_FLAG)? };
        Ok(made)
    }

    /// Sets the key's property `name` to `value` before it is finalized.
    #[allow(unsafe_code, reason = "Sets one property of our own key.")]
    fn set(&self, name: PCWSTR, value: u32) -> Result<()> {
        let bytes = value.to_le_bytes();
        // SAFETY: the key is ours and live; `bytes` outlives the call.
        unsafe { NCryptSetProperty(self.object(), name, &bytes, NCRYPT_SILENT_FLAG) }
    }

    /// The key's handle, which lives as long as `self`.
    #[must_use]
    pub const fn handle(&self) -> NCRYPT_KEY_HANDLE {
        self.key
    }

    /// The key as a plain object.
    const fn object(&self) -> NCRYPT_HANDLE {
        NCRYPT_HANDLE(self.key.0)
    }
}

impl Drop for Key {
    #[allow(unsafe_code, reason = "Frees our own key, then its store.")]
    fn drop(&mut self) {
        for handle in [self.key.0, self.provider.0] {
            if handle != 0 {
                // SAFETY: each handle is ours and freed once; a key with no name is destroyed as it is freed.
                let _ = unsafe { NCryptFreeObject(NCRYPT_HANDLE(handle)) };
            }
        }
    }
}
