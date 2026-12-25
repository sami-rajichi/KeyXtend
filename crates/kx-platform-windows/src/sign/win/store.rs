//! The trusted list the certificate goes into: the PC's own (`LocalMachine\Root`), never a person's, as an elevated
//! program may run as another account (ADR-0115). A certificate of ours carries the table's mark beside it, and a
//! removal takes only one with that mark and our whole profile. Tests use a list in memory.

use super::super::table::CertTable;
use super::cert::{Cert, blob};
use super::profile::Profile;
use std::ffi::c_void;
use windows::Win32::Security::Cryptography::{
    CERT_CONTEXT, CERT_FIND_EXISTING, CERT_FRIENDLY_NAME_PROP_ID, CERT_OPEN_STORE_FLAGS,
    CERT_QUERY_ENCODING_TYPE, CERT_STORE_ADD_NEW, CERT_STORE_OPEN_EXISTING_FLAG,
    CERT_STORE_PROV_MEMORY, CERT_STORE_PROV_SYSTEM_W, CERT_STORE_READONLY_FLAG,
    CERT_SYSTEM_STORE_LOCAL_MACHINE, CertAddEncodedCertificateToStore, CertCloseStore,
    CertDeleteCertificateFromStore, CertDuplicateCertificateContext, CertEnumCertificatesInStore,
    CertFindCertificateInStore, CertGetCertificateContextProperty, CertOpenStore,
    CertSetCertificateContextProperty, HCERTSTORE, X509_ASN_ENCODING,
};
use windows::core::{Result, w};

/// The PC's trusted list of root certificates.
const ROOT: windows::core::PCWSTR = w!("Root");

/// An open list of certificates; dropping it closes it.
#[derive(Debug)]
pub struct Store(HCERTSTORE);

impl Store {
    /// The PC's own trusted list, which only an administrator changes.
    ///
    /// # Errors
    /// Windows' refusal, as without an administrator.
    pub fn machine() -> Result<Self> {
        Self::system(CERT_STORE_OPEN_EXISTING_FLAG)
    }

    /// The PC's own trusted list, to read only.
    ///
    /// # Errors
    /// Windows' refusal.
    pub fn machine_to_read() -> Result<Self> {
        Self::system(CERT_STORE_OPEN_EXISTING_FLAG | CERT_STORE_READONLY_FLAG)
    }

    /// A list in memory that no other program sees, for tests.
    ///
    /// # Errors
    /// Windows' refusal.
    #[allow(unsafe_code, reason = "Opens a list in memory.")]
    pub fn memory() -> Result<Self> {
        let none = CERT_QUERY_ENCODING_TYPE(0);
        // SAFETY: a memory list takes no parameter; the handle is ours to close.
        unsafe {
            CertOpenStore(
                CERT_STORE_PROV_MEMORY,
                none,
                None,
                CERT_OPEN_STORE_FLAGS(0),
                None,
            )
        }
        .map(Self)
    }

    /// The machine's trusted list, opened with `flags`.
    #[allow(unsafe_code, reason = "Opens the machine's trusted list by name.")]
    fn system(flags: CERT_OPEN_STORE_FLAGS) -> Result<Self> {
        let flags = CERT_OPEN_STORE_FLAGS(CERT_SYSTEM_STORE_LOCAL_MACHINE) | flags;
        let name = Some(ROOT.as_ptr().cast::<c_void>());
        let none = CERT_QUERY_ENCODING_TYPE(0);
        // SAFETY: the name is a constant text; the handle is ours to close.
        unsafe { CertOpenStore(CERT_STORE_PROV_SYSTEM_W, none, None, flags, name) }.map(Self)
    }

    /// Adds `cert` with the table's mark beside it; one there already is refused.
    ///
    /// # Errors
    /// Windows' refusal; a certificate added but not marked is taken out again.
    #[allow(unsafe_code, reason = "Adds a certificate and marks it.")]
    pub fn trust(&self, cert: &Cert, t: &CertTable) -> Result<()> {
        let mut added: *mut CERT_CONTEXT = std::ptr::null_mut();
        // SAFETY: the bytes outlive the call; the added context is ours to free.
        unsafe {
            CertAddEncodedCertificateToStore(
                Some(self.0),
                X509_ASN_ENCODING,
                cert.bytes(),
                CERT_STORE_ADD_NEW,
                Some(&raw mut added),
            )?;
        }
        let added = Cert::own(added)?;
        let mut mark: Vec<u8> = crate::wide(&t.mark)
            .iter()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let value = blob(&mut mark);
        // SAFETY: the context is live; Windows copies the mark.
        let marked = unsafe {
            CertSetCertificateContextProperty(
                added.context(),
                CERT_FRIENDLY_NAME_PROP_ID,
                0,
                Some((&raw const value).cast()),
            )
        };
        if marked.is_err() {
            Self::delete(added)?;
        }
        marked
    }

    /// Takes `cert` out of the list; one not there is no error.
    ///
    /// # Errors
    /// Windows' refusal.
    pub fn untrust(&self, cert: &Cert) -> Result<()> {
        self.find(cert)?.map_or(Ok(()), Self::delete)
    }

    /// The list's own hold on `cert`, found by its exact bytes, marked or not.
    ///
    /// # Errors
    /// Windows' refusal of a certificate that does not read.
    #[allow(unsafe_code, reason = "Finds one certificate by its bytes.")]
    pub fn find(&self, cert: &Cert) -> Result<Option<Cert>> {
        let at = Some(cert.context().cast::<c_void>());
        // SAFETY: the context lives past the call; a found one is ours to free.
        let found = unsafe {
            CertFindCertificateInStore(self.0, X509_ASN_ENCODING, 0, CERT_FIND_EXISTING, at, None)
        };
        if found.is_null() {
            Ok(None)
        } else {
            Cert::own(found).map(Some)
        }
    }

    /// One more hold on the same list, which stays open until both close.
    #[cfg(test)]
    #[allow(unsafe_code, reason = "Counts one more holder of an open list.")]
    pub(crate) fn share(&self) -> Self {
        // SAFETY: the list is open; Windows returns the same one with one more holder.
        Self(unsafe { windows::Win32::Security::Cryptography::CertDuplicateStore(self.0) })
    }

    /// The certificates in the list that are ours by the table `t`: its mark beside them and our profile.
    ///
    /// # Errors
    /// Windows' refusal of a certificate that does not read.
    #[allow(
        unsafe_code,
        reason = "Walks the list, keeping a hold on each certificate kept."
    )]
    pub fn ours(&self, t: &CertTable) -> Result<Vec<Cert>> {
        let mut found = Vec::new();
        let mut at: *mut CERT_CONTEXT = std::ptr::null_mut();
        loop {
            // SAFETY: Windows frees the context before `at`, and returns the next one or none.
            at = unsafe { CertEnumCertificatesInStore(self.0, Some(at.cast_const())) };
            if at.is_null() {
                return Ok(found);
            }
            // SAFETY: the context is live; the copy is one more hold on it, which `Cert` frees.
            let held =
                Cert::own(unsafe { CertDuplicateCertificateContext(Some(at.cast_const())) })?;
            if marked(&held, t) && Profile::of(&held).is_ok_and(|p| p.ours(t)) {
                found.push(held);
            }
        }
    }

    /// Takes every certificate of ours out of the list; how many went.
    ///
    /// # Errors
    /// Windows' refusal; those already taken stay out.
    pub fn untrust_ours(&self, t: &CertTable) -> Result<usize> {
        let ours = self.ours(t)?;
        let count = ours.len();
        ours.into_iter().try_for_each(Self::delete)?;
        Ok(count)
    }

    /// Deletes the held certificate `cert` from the list it came from.
    #[allow(
        unsafe_code,
        reason = "Deletes a certificate; Windows frees the hold given."
    )]
    fn delete(cert: Cert) -> Result<()> {
        let context = cert.context();
        std::mem::forget(cert);
        // SAFETY: the hold is given to Windows, which frees it whether or not the deletion succeeds.
        unsafe { CertDeleteCertificateFromStore(context) }
    }
}

impl Drop for Store {
    #[allow(unsafe_code, reason = "Closes our own list once.")]
    fn drop(&mut self) {
        // SAFETY: the handle is ours and closed once; holds on its certificates keep them alive.
        let _ = unsafe { CertCloseStore(Some(self.0), 0) };
    }
}

/// True when the mark beside `cert` is the table's.
#[allow(
    unsafe_code,
    reason = "Reads one property into a buffer of the size asked."
)]
fn marked(cert: &Cert, t: &CertTable) -> bool {
    let mut len = 0u32;
    let id = CERT_FRIENDLY_NAME_PROP_ID;
    // SAFETY: first only the size is asked; then the buffer holds that many bytes.
    let read = unsafe {
        if CertGetCertificateContextProperty(cert.context(), id, None, &raw mut len).is_err() {
            return false;
        }
        let mut units = vec![0u16; usize::try_from(len).unwrap_or_default().div_ceil(2)];
        let to = Some(units.as_mut_ptr().cast::<c_void>());
        CertGetCertificateContextProperty(cert.context(), id, to, &raw mut len).map(|()| units)
    };
    read.is_ok_and(|units| units == crate::wide(&t.mark))
}
