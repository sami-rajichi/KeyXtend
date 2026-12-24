//! What a certificate says of itself: its name, who issued it, what it may do and how long it lasts. A removal takes
//! only a certificate whose profile is ours, and the tests check a made one the same way.

use super::super::table::CertTable;
use super::cert::Cert;
use super::code::{decode, failed};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Security::Cryptography::{
    CERT_BASIC_CONSTRAINTS2_INFO, CERT_DIGITAL_SIGNATURE_KEY_USAGE, CERT_EXTENSION, CERT_INFO,
    CERT_X500_NAME_STR, CRYPT_BIT_BLOB, CRYPT_VERIFY_CERT_FLAGS,
    CRYPT_VERIFY_CERT_SIGN_ISSUER_CERT, CRYPT_VERIFY_CERT_SIGN_SUBJECT_CERT, CTL_USAGE,
    CertCompareCertificateName, CertNameToStrW, CryptVerifyCertificateSignatureEx,
    X509_ASN_ENCODING, X509_BASIC_CONSTRAINTS2, X509_ENHANCED_KEY_USAGE, X509_KEY_USAGE,
    szOID_BASIC_CONSTRAINTS2, szOID_ENHANCED_KEY_USAGE, szOID_KEY_USAGE,
    szOID_PKIX_KP_CODE_SIGNING,
};
use windows::core::{PCSTR, PSTR, Result};

/// What a certificate says of itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// Its name, as an X.500 text.
    pub subject: String,
    /// It issued itself, and its signature checks with its own key.
    pub self_signed: bool,
    /// Its usages' object ids; none when it names none, which allows any.
    pub usages: Option<Vec<String>>,
    /// Whether it is an authority, and whether that line is critical; none when it does not say.
    pub authority: Option<(bool, bool)>,
    /// Its key-usage byte, and whether that line is critical; none when it does not say.
    pub key_usage: Option<(u8, bool)>,
    /// The object id of its signature's algorithm.
    pub signature: String,
    /// Its first moment, in Windows' ticks of 100 ns since 1601.
    pub from: u64,
    /// Its last moment, in the same ticks.
    pub to: u64,
}

impl Profile {
    /// The profile of `cert`.
    ///
    /// # Errors
    /// Windows' refusal of a part that does not decode.
    #[allow(unsafe_code, reason = "Reads a live certificate's own parts.")]
    pub fn of(cert: &Cert) -> Result<Self> {
        // SAFETY: the context and its parts live as long as `cert`.
        let info: &CERT_INFO =
            unsafe { (*cert.context()).pCertInfo.as_ref() }.ok_or_else(failed)?;
        // SAFETY: the extensions are the certificate's own, `cExtension` of them.
        let extensions = unsafe { parts(info.rgExtension, info.cExtension) };
        let find = |oid: PCSTR| extensions.iter().find(|e| same(e.pszObjId, oid));
        Ok(Self {
            subject: name(info)?,
            self_signed: self_signed(cert, info),
            usages: find(szOID_ENHANCED_KEY_USAGE).map(usages).transpose()?,
            authority: find(szOID_BASIC_CONSTRAINTS2).map(authority).transpose()?,
            key_usage: find(szOID_KEY_USAGE).map(key_usage).transpose()?,
            // SAFETY: the algorithm's id is a text the certificate holds.
            signature: unsafe { info.SignatureAlgorithm.pszObjId.to_string() }
                .map_err(|_| failed())?,
            from: ticks(info.NotBefore),
            to: ticks(info.NotAfter),
        })
    }

    /// True when it is a certificate this helper makes under `t`: its name, issued by itself, for signing programs
    /// alone, no authority, and a key for signatures only.
    #[allow(unsafe_code, reason = "Reads a constant text.")]
    #[must_use]
    pub fn ours(&self, t: &CertTable) -> bool {
        // SAFETY: the id is a constant text.
        let code_signing = unsafe { szOID_PKIX_KP_CODE_SIGNING.to_string() }.unwrap_or_default();
        let sign_only = u8::try_from(CERT_DIGITAL_SIGNATURE_KEY_USAGE).ok();
        self.subject == t.subject
            && self.self_signed
            && self.usages == Some(vec![code_signing])
            && self.authority == Some((false, true))
            && self.key_usage.map(|k| (Some(k.0), k.1)) == Some((sign_only, true))
    }
}

/// `count` items from `at`, none for a null pointer.
///
/// # Safety
/// `at` must point to `count` live items for the borrow's life.
#[allow(unsafe_code, reason = "Views a live array Windows gave.")]
unsafe fn parts<'a, T>(at: *const T, count: u32) -> &'a [T] {
    let len = usize::try_from(count).unwrap_or_default();
    if at.is_null() || len == 0 {
        return &[];
    }
    // SAFETY: as the caller promises.
    unsafe { std::slice::from_raw_parts(at, len) }
}

/// True when the id `a` is the id `b`.
#[allow(
    unsafe_code,
    reason = "Compares two texts Windows or a constant holds."
)]
fn same(a: PSTR, b: PCSTR) -> bool {
    // SAFETY: both are texts ending with a null, from the certificate or a constant.
    unsafe { !a.is_null() && a.as_bytes() == b.as_bytes() }
}

/// The certificate's name as an X.500 text.
#[allow(unsafe_code, reason = "Writes a name into a buffer of the size asked.")]
fn name(info: &CERT_INFO) -> Result<String> {
    // SAFETY: first only the size is asked; then the buffer holds it.
    let len = unsafe {
        CertNameToStrW(
            X509_ASN_ENCODING,
            &raw const info.Subject,
            CERT_X500_NAME_STR,
            None,
        )
    };
    let mut out = vec![0u16; usize::try_from(len).unwrap_or_default()];
    // SAFETY: as above.
    let got = unsafe {
        CertNameToStrW(
            X509_ASN_ENCODING,
            &raw const info.Subject,
            CERT_X500_NAME_STR,
            Some(&mut out),
        )
    };
    let end = usize::try_from(got).unwrap_or_default().saturating_sub(1);
    String::from_utf16(out.get(..end).ok_or_else(failed)?).map_err(|_| failed())
}

/// True when the certificate issued itself and its signature checks with its own key.
#[allow(
    unsafe_code,
    reason = "Compares names and checks a signature of live parts."
)]
fn self_signed(cert: &Cert, info: &CERT_INFO) -> bool {
    let ctx = cert.context().cast();
    let (subject, issuer) = (
        CRYPT_VERIFY_CERT_SIGN_SUBJECT_CERT,
        CRYPT_VERIFY_CERT_SIGN_ISSUER_CERT,
    );
    // SAFETY: both names and the context live as long as `cert`.
    unsafe {
        let named = CertCompareCertificateName(
            X509_ASN_ENCODING,
            &raw const info.Issuer,
            &raw const info.Subject,
        );
        let plain = CRYPT_VERIFY_CERT_FLAGS(0);
        let signed = CryptVerifyCertificateSignatureEx(
            None,
            X509_ASN_ENCODING,
            subject,
            ctx,
            issuer,
            Some(ctx),
            plain,
            None,
        );
        named.as_bool() && signed.is_ok()
    }
}

/// The extension's value, as its own bytes.
#[allow(unsafe_code, reason = "Views an extension's own value.")]
fn value(e: &CERT_EXTENSION) -> &[u8] {
    // SAFETY: the value is the extension's own, `cbData` bytes.
    unsafe { parts(e.Value.pbData, e.Value.cbData) }
}

/// The usages an enhanced-key-usage extension names.
#[allow(unsafe_code, reason = "Reads a decoded structure in its own buffer.")]
fn usages(e: &CERT_EXTENSION) -> Result<Vec<String>> {
    let buffer = decode(X509_ENHANCED_KEY_USAGE, value(e))?;
    // SAFETY: Windows wrote the structure at the buffer's start, its ids after it, all in `buffer`.
    unsafe {
        let usage = &*buffer.as_ptr().cast::<CTL_USAGE>();
        let ids = parts(usage.rgpszUsageIdentifier, usage.cUsageIdentifier);
        ids.iter()
            .map(|id| id.to_string().map_err(|_| failed()))
            .collect()
    }
}

/// Whether a basic-constraints extension makes an authority, and whether it is critical.
#[allow(unsafe_code, reason = "Reads a decoded structure in its own buffer.")]
fn authority(e: &CERT_EXTENSION) -> Result<(bool, bool)> {
    let buffer = decode(X509_BASIC_CONSTRAINTS2, value(e))?;
    // SAFETY: Windows wrote the structure at the buffer's start.
    let info = unsafe { &*buffer.as_ptr().cast::<CERT_BASIC_CONSTRAINTS2_INFO>() };
    Ok((info.fCA.as_bool(), e.fCritical.as_bool()))
}

/// The first byte of a key-usage extension, and whether it is critical.
#[allow(unsafe_code, reason = "Reads a decoded structure in its own buffer.")]
fn key_usage(e: &CERT_EXTENSION) -> Result<(u8, bool)> {
    let buffer = decode(X509_KEY_USAGE, value(e))?;
    // SAFETY: Windows wrote the bits' structure at the buffer's start, its bytes after it.
    let first = unsafe {
        let bits = &*buffer.as_ptr().cast::<CRYPT_BIT_BLOB>();
        parts(bits.pbData, bits.cbData).first().copied()
    };
    Ok((first.unwrap_or_default(), e.fCritical.as_bool()))
}

/// A moment as one number of ticks.
fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}
