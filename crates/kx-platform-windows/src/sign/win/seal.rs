//! The signature on the held copy, and its check as Windows makes it before it gives a program uiAccess. Neither asks
//! the network: the signature holds no time stamp, and the check reads no list from afar.

use super::cert::Cert;
use super::held::Held;
use windows::Win32::Foundation::{HWND, INVALID_HANDLE_VALUE, TRUST_E_FAIL};
use windows::Win32::Security::Cryptography::{
    CALG_SHA_256, SIGNER_CERT, SIGNER_CERT_0, SIGNER_CERT_POLICY_CHAIN, SIGNER_CERT_STORE,
    SIGNER_CERT_STORE_INFO, SIGNER_CONTEXT, SIGNER_FILE_INFO, SIGNER_NO_ATTR, SIGNER_SIGN_FLAGS,
    SIGNER_SIGNATURE_INFO, SIGNER_SUBJECT_FILE, SIGNER_SUBJECT_INFO, SIGNER_SUBJECT_INFO_0,
    SignerFreeSignerContext, SignerSignEx2,
};
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE,
    WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvSignerFromChain,
    WTHelperProvDataFromStateData, WinVerifyTrust,
};
use windows::core::{HRESULT, HSTRING, PCSTR, PCWSTR, Result};

/// What Windows says of a copy's signature: its answer, and the certificate that signed, when it found one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Zero when the signature holds and leads to a trusted certificate.
    pub answer: HRESULT,
    /// The signer's certificate, as its bytes.
    pub signer: Option<Vec<u8>>,
}

/// The size of `T` for a structure's own size field.
fn size<T>() -> u32 {
    u32::try_from(size_of::<T>()).unwrap_or_default()
}

/// The file to sign, through its handle, at `index` among its signatures.
fn subject(file: &mut SIGNER_FILE_INFO, index: &mut u32) -> SIGNER_SUBJECT_INFO {
    SIGNER_SUBJECT_INFO {
        cbSize: size::<SIGNER_SUBJECT_INFO>(),
        pdwIndex: index,
        dwSubjectChoice: SIGNER_SUBJECT_FILE,
        Anonymous: SIGNER_SUBJECT_INFO_0 {
            pSignerFileInfo: file,
        },
    }
}

/// The certificate that signs, with its chain inside the signature.
fn signer(held: &mut SIGNER_CERT_STORE_INFO) -> SIGNER_CERT {
    SIGNER_CERT {
        cbSize: size::<SIGNER_CERT>(),
        dwCertChoice: SIGNER_CERT_STORE,
        Anonymous: SIGNER_CERT_0 {
            pCertStoreInfo: held,
        },
        hwnd: HWND::default(),
    }
}

/// A signature by SHA-256, with no attributes.
fn sha256() -> SIGNER_SIGNATURE_INFO {
    SIGNER_SIGNATURE_INFO {
        cbSize: size::<SIGNER_SIGNATURE_INFO>(),
        algidHash: CALG_SHA_256,
        dwAttrChoice: SIGNER_NO_ATTR,
        ..Default::default()
    }
}

/// Signs the held copy with the key tied to `cert`, by SHA-256, with no time stamp.
///
/// # Errors
/// Windows' refusal, as when no key is tied to `cert`.
#[allow(unsafe_code, reason = "Signs our own held file through its handle.")]
pub fn sign(copy: &Held, cert: &Cert) -> Result<()> {
    let name = HSTRING::from(copy.path());
    let mut index = 0u32;
    let mut file = SIGNER_FILE_INFO {
        cbSize: size::<SIGNER_FILE_INFO>(),
        pwszFileName: PCWSTR(name.as_ptr()),
        hFile: copy.handle(),
    };
    let mut held = SIGNER_CERT_STORE_INFO {
        cbSize: size::<SIGNER_CERT_STORE_INFO>(),
        pSigningCert: cert.context(),
        dwCertPolicy: SIGNER_CERT_POLICY_CHAIN,
        ..Default::default()
    };
    let how = sha256();
    let (what, by) = (subject(&mut file, &mut index), signer(&mut held));
    let mut made: *mut SIGNER_CONTEXT = std::ptr::null_mut();
    let (plain, oid, url) = (SIGNER_SIGN_FLAGS(0), PCSTR::null(), PCWSTR::null());
    // SAFETY: every structure and name above lives past the call; a context made is freed once.
    unsafe {
        let (what, by, how) = (&raw const what, &raw const by, &raw const how);
        SignerSignEx2(
            plain,
            what,
            by,
            how,
            None,
            None,
            oid,
            url,
            None,
            None,
            &raw mut made,
            None,
            None,
        )?;
        if !made.is_null() {
            SignerFreeSignerContext(made)?;
        }
    }
    Ok(())
}

/// What Windows says of the held copy's signature, by the default rules for programs.
#[allow(
    unsafe_code,
    reason = "Asks Windows to check our own held file, then frees its state."
)]
pub fn verdict(copy: &Held) -> Verdict {
    let name = HSTRING::from(copy.path());
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size::<WINTRUST_FILE_INFO>(),
        pcwszFilePath: PCWSTR(name.as_ptr()),
        hFile: copy.handle(),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size::<WINTRUST_DATA>(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &raw mut file,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let no_window = HWND(INVALID_HANDLE_VALUE.0);
    let state = &raw mut data;
    // SAFETY: the structures live past both calls; the second frees the state the first kept.
    unsafe {
        let answer = HRESULT(WinVerifyTrust(no_window, &raw mut action, state.cast()));
        let signer = signer_of(&*state);
        (*state).dwStateAction = WTD_STATEACTION_CLOSE;
        let _ = WinVerifyTrust(no_window, &raw mut action, state.cast());
        Verdict { answer, signer }
    }
}

/// The certificate that signed, from the state a check kept.
///
/// # Safety
/// `data` must hold the live state of a check that has not been closed.
#[allow(
    unsafe_code,
    reason = "Reads the signer from Windows' live check state."
)]
unsafe fn signer_of(data: &WINTRUST_DATA) -> Option<Vec<u8>> {
    // SAFETY: as the caller promises; each pointer is checked before it is read.
    unsafe {
        let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
        if provider.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0).as_ref()?;
        let first = signer
            .pasCertChain
            .as_ref()
            .filter(|_| signer.csCertChain > 0)?;
        let cert = first.pCert.as_ref()?;
        let len = usize::try_from(cert.cbCertEncoded).ok()?;
        Some(std::slice::from_raw_parts(cert.pbCertEncoded, len).to_vec())
    }
}

/// Fails unless Windows trusts the held copy's signature and `cert` made it.
///
/// # Errors
/// Windows' answer, or a trust failure when another certificate signed.
pub fn check(copy: &Held, cert: &Cert) -> Result<()> {
    let v = verdict(copy);
    v.answer.ok()?;
    let ours = v.signer.as_deref() == Some(cert.bytes());
    ours.then_some(()).ok_or_else(|| TRUST_E_FAIL.into())
}
