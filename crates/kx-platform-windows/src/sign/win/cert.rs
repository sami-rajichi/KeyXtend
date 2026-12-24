//! The certificate of one run: issued by its own key, it may only sign programs, is no authority, and lasts the table's
//! years around the moment it is made. `Profile` reads any certificate the same way, so a removal and the tests agree.

use super::super::table::CertTable;
use super::code::{encode, failed, last};
use super::key::Key;
use std::ptr::NonNull;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Security::Cryptography::{
    CERT_BASIC_CONSTRAINTS2_INFO, CERT_CONTEXT, CERT_CREATE_SELFSIGN_NO_KEY_INFO,
    CERT_DIGITAL_SIGNATURE_KEY_USAGE, CERT_EXTENSION, CERT_EXTENSIONS, CERT_X500_NAME_STR,
    CRYPT_ALGORITHM_IDENTIFIER, CRYPT_BIT_BLOB, CRYPT_INTEGER_BLOB, CTL_USAGE,
    CertCreateCertificateContext, CertCreateSelfSignCertificate, CertDuplicateCertificateContext,
    CertFreeCertificateContext, CertStrToNameW, HCRYPTPROV_OR_NCRYPT_KEY_HANDLE, X509_ASN_ENCODING,
    X509_BASIC_CONSTRAINTS2, X509_ENHANCED_KEY_USAGE, X509_KEY_USAGE, szOID_BASIC_CONSTRAINTS2,
    szOID_ENHANCED_KEY_USAGE, szOID_KEY_USAGE, szOID_PKIX_KP_CODE_SIGNING, szOID_RSA_SHA256RSA,
};
use windows::Win32::System::SystemInformation::GetSystemTime;
use windows::core::{HSTRING, PCSTR, PSTR, Result};

/// The bits a key-usage byte leaves unused when only its first one, a digital signature, is set.
const ONE_BIT_UNUSED: u32 = 7;
/// The day a 29 February becomes in a year without one.
const FEBRUARY: (u16, u16, u16) = (2, 29, 28);

/// A certificate held by this process; dropping it frees it.
#[derive(Debug)]
pub struct Cert(NonNull<CERT_CONTEXT>);

impl Cert {
    /// A new certificate for `key`, as the table `t` describes it, signed by that key itself.
    ///
    /// # Errors
    /// Windows' refusal.
    #[allow(unsafe_code, reason = "Makes a certificate from live buffers.")]
    pub fn make(key: &Key, t: &CertTable) -> Result<Self> {
        let mut name = subject(&t.subject)?;
        let mut limits = limits()?;
        let mut list = limits
            .each_mut()
            .map(|(oid, critical, value)| extension(oid.0, *critical, value));
        let extensions = CERT_EXTENSIONS {
            cExtension: u32::try_from(list.len()).unwrap_or_default(),
            rgExtension: list.as_mut_ptr(),
        };
        let algorithm = CRYPT_ALGORITHM_IDENTIFIER {
            pszObjId: PSTR(szOID_RSA_SHA256RSA.0.cast_mut()),
            ..Default::default()
        };
        let (from, to) = lifetime(t)?;
        let issuer = blob(&mut name);
        let key = HCRYPTPROV_OR_NCRYPT_KEY_HANDLE(key.handle().0);
        let flags = CERT_CREATE_SELFSIGN_NO_KEY_INFO;
        // SAFETY: every buffer above lives past the call; the returned context is ours to free.
        let made = unsafe {
            let times = (Some(&raw const from), Some(&raw const to));
            let alg = Some(&raw const algorithm);
            CertCreateSelfSignCertificate(
                Some(key),
                &raw const issuer,
                flags,
                None,
                alg,
                times.0,
                times.1,
                Some(&raw const extensions),
            )
        };
        NonNull::new(made).map(Self).ok_or_else(last)
    }

    /// The certificate whose encoded bytes are `bytes`.
    ///
    /// # Errors
    /// Windows' refusal of bytes that are no certificate.
    #[allow(unsafe_code, reason = "Decodes a certificate from a live buffer.")]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        // SAFETY: Windows copies the bytes; the context is ours to free.
        let made = unsafe { CertCreateCertificateContext(X509_ASN_ENCODING, bytes) };
        NonNull::new(made).map(Self).ok_or_else(last)
    }

    /// Holds `context`, which the caller gives up.
    pub(super) fn own(context: *mut CERT_CONTEXT) -> Result<Self> {
        NonNull::new(context).map(Self).ok_or_else(failed)
    }

    /// The certificate's context, which lives as long as `self`.
    #[must_use]
    pub const fn context(&self) -> *const CERT_CONTEXT {
        self.0.as_ptr()
    }

    /// The certificate's encoded bytes.
    #[allow(unsafe_code, reason = "Reads our live context's own buffer.")]
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: the context lives as long as `self`, and Windows keeps its bytes with it.
        unsafe {
            let c = self.0.as_ref();
            let len = usize::try_from(c.cbCertEncoded).unwrap_or_default();
            std::slice::from_raw_parts(c.pbCertEncoded, len)
        }
    }
}

impl Cert {
    /// One more hold on the same certificate, freed on its own.
    ///
    /// # Errors
    /// Windows' refusal, which leaves `self` as it was.
    #[allow(unsafe_code, reason = "Counts one more holder of a live context.")]
    pub fn dup(&self) -> Result<Self> {
        // SAFETY: the context is live; Windows returns the same one with one more holder, or none.
        Self::own(unsafe { CertDuplicateCertificateContext(Some(self.context())) })
    }
}

impl Drop for Cert {
    #[allow(unsafe_code, reason = "Frees our own context once.")]
    fn drop(&mut self) {
        // SAFETY: the context is ours and freed once.
        let _ = unsafe { CertFreeCertificateContext(Some(self.context())) };
    }
}

/// The encoded lines that limit a certificate, each with its id and whether it is critical: it signs programs alone,
/// is no authority, and its key makes signatures only.
fn limits() -> Result<[(PCSTR, bool, Vec<u8>); 3]> {
    let mut ids = [PSTR(szOID_PKIX_KP_CODE_SIGNING.0.cast_mut())];
    let only = CTL_USAGE {
        cUsageIdentifier: u32::try_from(ids.len()).unwrap_or_default(),
        rgpszUsageIdentifier: ids.as_mut_ptr(),
    };
    let usage = encode(X509_ENHANCED_KEY_USAGE, &only)?;
    let basic = encode(
        X509_BASIC_CONSTRAINTS2,
        &CERT_BASIC_CONSTRAINTS2_INFO::default(),
    )?;
    let mut sign_only = [u8::try_from(CERT_DIGITAL_SIGNATURE_KEY_USAGE).unwrap_or_default()];
    let bits = CRYPT_BIT_BLOB {
        cbData: 1,
        pbData: sign_only.as_mut_ptr(),
        cUnusedBits: ONE_BIT_UNUSED,
    };
    let uses = encode(X509_KEY_USAGE, &bits)?;
    Ok([
        (szOID_ENHANCED_KEY_USAGE, false, usage),
        (szOID_BASIC_CONSTRAINTS2, true, basic),
        (szOID_KEY_USAGE, true, uses),
    ])
}

/// The extension `oid`, critical as said, over the encoded `value`.
fn extension(oid: *const u8, critical: bool, value: &mut [u8]) -> CERT_EXTENSION {
    CERT_EXTENSION {
        pszObjId: PSTR(oid.cast_mut()),
        fCritical: critical.into(),
        Value: blob(value),
    }
}

/// `bytes` as Windows' blob; the bytes must outlive its use.
pub(super) fn blob(bytes: &mut [u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(bytes.len()).unwrap_or_default(),
        pbData: bytes.as_mut_ptr(),
    }
}

/// The X.500 `text` encoded as a name.
#[allow(
    unsafe_code,
    reason = "Encodes a name into a buffer of the size asked."
)]
pub(super) fn subject(text: &str) -> Result<Vec<u8>> {
    let text = HSTRING::from(text);
    let mut len = 0u32;
    // SAFETY: first only the size is asked, then the buffer holds that size.
    unsafe {
        CertStrToNameW(
            X509_ASN_ENCODING,
            &text,
            CERT_X500_NAME_STR,
            None,
            None,
            &raw mut len,
            None,
        )?;
        let mut out = vec![0u8; usize::try_from(len).unwrap_or_default()];
        let to = Some(out.as_mut_ptr());
        CertStrToNameW(
            X509_ASN_ENCODING,
            &text,
            CERT_X500_NAME_STR,
            None,
            to,
            &raw mut len,
            None,
        )?;
        out.truncate(usize::try_from(len).unwrap_or_default());
        Ok(out)
    }
}

/// From the table's years before now to its years after, in UTC.
#[allow(unsafe_code, reason = "Reads the clock.")]
fn lifetime(t: &CertTable) -> Result<(SYSTEMTIME, SYSTEMTIME)> {
    // SAFETY: a plain read of the clock.
    let now = unsafe { GetSystemTime() };
    let back = now.wYear.checked_sub(t.years_before);
    let ahead = now.wYear.checked_add(t.years_after);
    let (Some(back), Some(ahead)) = (back, ahead) else {
        return Err(failed());
    };
    Ok((in_year(now, back), in_year(now, ahead)))
}

/// The same moment as `now` in `year`; 29 February becomes the 28th where that year has none.
pub(super) fn in_year(now: SYSTEMTIME, year: u16) -> SYSTEMTIME {
    let (month, day, short) = FEBRUARY;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let skipped = now.wMonth == month && now.wDay == day && !leap;
    SYSTEMTIME {
        wYear: year,
        wDay: if skipped { short } else { now.wDay },
        ..now
    }
}
