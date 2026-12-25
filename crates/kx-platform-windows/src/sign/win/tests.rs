//! The key, the certificate and the trusted list with Windows' real crypto, in lists in memory: nothing here touches
//! the PC's own lists.
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    reason = "reads a key and makes a foreign certificate; a failed setup should fail the test"
)]

use super::cert::{Cert, in_year};
use super::profile::Profile;
use super::store::Store;
use super::{Signer, key::Key};
use crate::sign::table::{TABLE, Table};
use windows::Win32::Foundation::{CRYPT_E_EXISTS, FILETIME, SYSTEMTIME};
use windows::Win32::Security::Cryptography::{
    BCRYPT_RSAFULLPRIVATE_BLOB, BCRYPT_RSAPRIVATE_BLOB, BCRYPT_RSAPUBLIC_BLOB,
    CERT_CREATE_SELFSIGN_FLAGS, CRYPT_ACQUIRE_ALLOW_NCRYPT_KEY_FLAG, CRYPT_ACQUIRE_CACHE_FLAG,
    CRYPT_ACQUIRE_SILENT_FLAG, CertCreateSelfSignCertificate, CryptAcquireCertificatePrivateKey,
    HCRYPTPROV_OR_NCRYPT_KEY_HANDLE, NCRYPT_FLAGS, NCRYPT_HANDLE, NCRYPT_LENGTH_PROPERTY,
    NCRYPT_PKCS8_PRIVATE_KEY_BLOB, NCryptExportKey, NCryptGetProperty, szOID_RSA_SHA256RSA,
};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::core::PCWSTR;

/// Windows' ticks in a day.
const DAY: u64 = 864_000_000_000;
/// Days in a year, short and long.
const YEAR: (u64, u64) = (365, 366);

fn table() -> Table {
    TABLE.clone().unwrap()
}

/// Now, in Windows' ticks.
fn now() -> u64 {
    // SAFETY: a plain read of the clock.
    let t: FILETIME = unsafe { GetSystemTimeAsFileTime() };
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

/// True when `ticks` span `years`, long or short.
fn spans(ticks: u64, years: u16) -> bool {
    let days = ticks / DAY;
    let years = u64::from(years);
    (years * YEAR.0..=years * YEAR.1).contains(&days)
}

#[test]
fn a_new_certificate_signs_programs_only_and_lasts_as_set() {
    let t = table();
    let signer = Signer::new(&t).unwrap();
    let p = Profile::of(signer.cert()).unwrap();
    // SAFETY: a constant text.
    let sha256 = unsafe { szOID_RSA_SHA256RSA.to_string() }.unwrap();
    assert_eq!(
        (p.subject.as_str(), p.signature.as_str()),
        (t.certificate.subject.as_str(), sha256.as_str())
    );
    assert_eq!(
        p.usages.as_deref(),
        Some(["1.3.6.1.5.5.7.3.3".to_string()].as_slice())
    );
    assert_eq!(
        (p.authority, p.key_usage),
        (Some((false, true)), Some((0x80, true)))
    );
    assert!(p.self_signed && p.ours(&t.certificate));
    let c = &t.certificate;
    assert!(
        spans(now() - p.from, c.years_before),
        "from {} years back",
        c.years_before
    );
    assert!(
        spans(p.to - now(), c.years_after),
        "to {} years ahead",
        c.years_after
    );
}

/// What exporting `key` as `blob` gives.
fn export(key: &Key, blob: PCWSTR) -> windows::core::Result<u32> {
    let mut len = 0u32;
    // SAFETY: only the size is asked, of a live key.
    unsafe {
        NCryptExportKey(
            key.handle(),
            None,
            blob,
            None,
            None,
            &raw mut len,
            NCRYPT_FLAGS(0),
        )
    }
    .map(|()| len)
}

#[test]
fn the_key_cannot_be_read_out_and_has_the_tables_size() {
    let t = table();
    let key = Key::new(&t.key).unwrap();
    assert!(
        export(&key, BCRYPT_RSAPUBLIC_BLOB).is_ok(),
        "its public part reads"
    );
    for blob in [
        BCRYPT_RSAPRIVATE_BLOB,
        BCRYPT_RSAFULLPRIVATE_BLOB,
        NCRYPT_PKCS8_PRIVATE_KEY_BLOB,
    ] {
        assert!(export(&key, blob).is_err(), "no private part reads");
    }
    let mut bits = [0u8; 4];
    let mut len = 0u32;
    let object = NCRYPT_HANDLE(key.handle().0);
    // SAFETY: a live key; the buffer holds the four bytes asked.
    unsafe {
        NCryptGetProperty(
            object,
            NCRYPT_LENGTH_PROPERTY,
            Some(&mut bits),
            &raw mut len,
            windows::Win32::Security::OBJECT_SECURITY_INFORMATION(0),
        )
    }
    .unwrap();
    assert_eq!(u32::from_le_bytes(bits), t.key.bits);
}

/// True when Windows finds a private key for `cert`.
fn has_key(cert: &Cert) -> bool {
    let mut handle = HCRYPTPROV_OR_NCRYPT_KEY_HANDLE::default();
    let mut free = windows::core::BOOL::default();
    let flags =
        CRYPT_ACQUIRE_ALLOW_NCRYPT_KEY_FLAG | CRYPT_ACQUIRE_SILENT_FLAG | CRYPT_ACQUIRE_CACHE_FLAG;
    // SAFETY: a live certificate; a handle Windows says is ours to free is not kept, as the test only asks.
    let got = unsafe {
        CryptAcquireCertificatePrivateKey(
            cert.context(),
            flags,
            None,
            &raw mut handle,
            None,
            Some(&raw mut free),
        )
    };
    assert!(!free.as_bool(), "the tie is borrowed, never handed over");
    got.is_ok()
}

#[test]
fn the_certificate_has_its_key_only_while_the_signer_lives() {
    let signer = Signer::new(&table()).unwrap();
    let held = signer.cert().dup().unwrap();
    assert!(has_key(&held));
    drop(signer);
    assert!(!has_key(&held), "the key went with the signer");
    assert!(
        Profile::of(&held).is_ok(),
        "the certificate itself stays readable"
    );
}

/// A certificate for `key` under `subject` that names no usage and no limit, so it could do anything.
fn wide_open(key: &Key, subject: &str) -> Cert {
    let mut name = super::cert::subject(subject).unwrap();
    let issuer = super::cert::blob(&mut name);
    let handle = HCRYPTPROV_OR_NCRYPT_KEY_HANDLE(key.handle().0);
    // SAFETY: the name outlives the call; the context is ours.
    let made = unsafe {
        CertCreateSelfSignCertificate(
            Some(handle),
            &raw const issuer,
            CERT_CREATE_SELFSIGN_FLAGS(2),
            None,
            None,
            None,
            None,
            None,
        )
    };
    Cert::own(made).unwrap()
}

#[test]
fn a_list_holds_ours_by_its_mark_and_profile_and_a_removal_takes_only_those() {
    let t = table();
    let list = Store::memory().unwrap();
    let (ours, again) = (Signer::new(&t).unwrap(), Signer::new(&t).unwrap());
    list.trust(ours.cert(), &t.certificate).unwrap();
    list.trust(again.cert(), &t.certificate).unwrap();
    let key = Key::new(&t.key).unwrap();
    let wider = wide_open(&key, &t.certificate.subject);
    list.trust(&wider, &t.certificate).unwrap();
    let mut unmarked = t.certificate.clone();
    unmarked.mark = "Another product".into();
    let other = Signer::new(&t).unwrap();
    list.trust(other.cert(), &unmarked).unwrap();
    let mut named = t.clone();
    named.certificate.subject = "CN=Another product".into();
    let renamed = Signer::new(&named).unwrap();
    list.trust(renamed.cert(), &t.certificate).unwrap();

    let mut found: Vec<Vec<u8>> = list
        .ours(&t.certificate)
        .unwrap()
        .iter()
        .map(|c| c.bytes().to_vec())
        .collect();
    let mut want = [ours.cert().bytes().to_vec(), again.cert().bytes().to_vec()];
    found.sort();
    want.sort();
    assert_eq!(found, want, "both runs' certificates, and no other");
    list.untrust(ours.cert()).unwrap();
    assert_eq!(
        list.ours(&t.certificate).unwrap().len(),
        1,
        "one run's undo takes its own alone"
    );
    assert_eq!(list.untrust_ours(&t.certificate).unwrap(), 1);
    assert!(list.ours(&t.certificate).unwrap().is_empty());
    for kept in [&wider, other.cert(), renamed.cert()] {
        assert!(list.untrust(kept).is_ok(), "the others stayed in the list");
    }
}

#[test]
fn the_same_certificate_is_not_added_twice_and_taking_one_not_there_is_no_error() {
    let t = table();
    let list = Store::memory().unwrap();
    let signer = Signer::new(&t).unwrap();
    list.untrust(signer.cert()).unwrap();
    list.trust(signer.cert(), &t.certificate).unwrap();
    let twice = list.trust(signer.cert(), &t.certificate).unwrap_err();
    assert_eq!(twice.code(), CRYPT_E_EXISTS);
}

#[test]
fn the_machines_list_opens_to_read() {
    assert!(Store::machine_to_read().is_ok());
}

#[test]
fn a_29th_of_february_becomes_the_28th_in_a_year_without_one() {
    let leap = SYSTEMTIME {
        wYear: 2028,
        wMonth: 2,
        wDay: 29,
        wHour: 9,
        ..Default::default()
    };
    assert_eq!(
        (in_year(leap, 2128).wDay, in_year(leap, 2128).wHour),
        (29, 9),
        "2128 has one"
    );
    assert_eq!(in_year(leap, 2100).wDay, 28, "2100 has none");
    assert_eq!(in_year(leap, 2003).wDay, 28);
    let plain = SYSTEMTIME {
        wYear: 2026,
        wMonth: 12,
        wDay: 21,
        ..Default::default()
    };
    assert_eq!(
        (in_year(plain, 2126).wYear, in_year(plain, 2126).wDay),
        (2126, 21)
    );
}

mod run;
mod seal;
