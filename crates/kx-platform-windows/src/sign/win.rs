//! Windows' side of the signing: the key, the certificate and its profile, the trusted list, the held copy, the
//! signature and its check.

pub mod cert;
mod code;
pub mod held;
pub mod key;
pub mod machine;
pub mod profile;
pub mod seal;
pub mod store;

use super::table::Table;
use cert::Cert;
use key::Key;
pub use machine::Machine;
use windows::Win32::Security::Cryptography::{
    CERT_KEY_CONTEXT, CERT_KEY_CONTEXT_0, CERT_KEY_CONTEXT_PROP_ID, CERT_NCRYPT_KEY_SPEC,
    CERT_STORE_NO_CRYPT_RELEASE_FLAG, CertSetCertificateContextProperty,
};
use windows::core::Result;

/// A new key and its certificate, tied so the certificate signs with that key; dropping it destroys the key.
#[derive(Debug)]
pub struct Signer {
    cert: Cert,
    key: Key,
}

impl Signer {
    /// A new key and certificate as the table `t` describes them.
    ///
    /// # Errors
    /// Windows' refusal; whatever was made is destroyed.
    #[allow(
        unsafe_code,
        reason = "Ties our key to our certificate in this process only."
    )]
    pub fn new(t: &Table) -> Result<Self> {
        let key = Key::new(&t.key)?;
        let cert = Cert::make(&key, &t.certificate)?;
        let tie = CERT_KEY_CONTEXT {
            cbSize: u32::try_from(size_of::<CERT_KEY_CONTEXT>()).unwrap_or_default(),
            Anonymous: CERT_KEY_CONTEXT_0 {
                hNCryptKey: key.handle(),
            },
            dwKeySpec: CERT_NCRYPT_KEY_SPEC.0,
        };
        let keep = CERT_STORE_NO_CRYPT_RELEASE_FLAG.0;
        // SAFETY: the context is ours; the key outlives the tie, which `Drop` undoes first, and Windows never frees it.
        unsafe {
            CertSetCertificateContextProperty(
                cert.context(),
                CERT_KEY_CONTEXT_PROP_ID,
                keep,
                Some((&raw const tie).cast()),
            )?;
        }
        Ok(Self { cert, key })
    }

    /// The certificate.
    #[must_use]
    pub const fn cert(&self) -> &Cert {
        &self.cert
    }

    /// The key.
    #[must_use]
    pub const fn key(&self) -> &Key {
        &self.key
    }
}

impl Drop for Signer {
    #[allow(unsafe_code, reason = "Unties the key from our certificate.")]
    fn drop(&mut self) {
        let keep = CERT_STORE_NO_CRYPT_RELEASE_FLAG.0;
        // SAFETY: the context is ours; with no value the tie goes, never freeing the key, which is destroyed after.
        let _ = unsafe {
            CertSetCertificateContextProperty(
                self.cert.context(),
                CERT_KEY_CONTEXT_PROP_ID,
                keep,
                None,
            )
        };
    }
}

#[cfg(test)]
mod tests;
