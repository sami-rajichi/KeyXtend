//! A held copy signed and checked by Windows' own rules. Its certificate is in no trusted list here, so Windows answers
//! with an untrusted root, and still names our certificate as the signer.

use super::super::Signer;
use super::super::held::{Held, read_program};
use super::super::seal::{check, sign, verdict};
use super::table;
use kx_test_support::tempdir::TempDir;
use std::io::Read;
use std::process::{Command, Stdio};
use windows::Win32::Foundation::{
    CERT_E_UNTRUSTEDROOT, ERROR_FILE_EXISTS, ERROR_SHARING_VIOLATION, TRUST_E_BAD_DIGEST,
    TRUST_E_NOSIGNATURE,
};

/// The most bytes a test reads back.
const MOST: u64 = 1 << 30;
/// A byte in the program's first section, which the signature covers.
const CODE: u64 = 0x400;
/// The ignored test a running copy of this file runs, which waits for its input to end.
const WAITER: &str = "sign::win::tests::seal::holds_until_its_input_ends";

/// This test's own program, a real one to sign.
fn program() -> Vec<u8> {
    std::fs::read(std::env::current_exe().unwrap()).unwrap()
}

#[test]
fn a_signed_copy_names_our_certificate_and_is_untrusted_only_by_its_root() {
    let dir = TempDir::new("sign-seal").unwrap();
    let copy = Held::write(&dir.path().join("copy.exe"), &program()).unwrap();
    assert_eq!(
        verdict(&copy).answer,
        TRUST_E_NOSIGNATURE,
        "unsigned at first"
    );
    let signer = Signer::new(&table()).unwrap();
    sign(&copy, signer.cert()).unwrap();
    let v = verdict(&copy);
    assert_eq!(v.answer, CERT_E_UNTRUSTEDROOT, "here no list trusts it");
    assert_eq!(v.signer.as_deref(), Some(signer.cert().bytes()));
    assert_eq!(
        check(&copy, signer.cert()).unwrap_err().code(),
        CERT_E_UNTRUSTEDROOT
    );
}

#[test]
fn a_byte_changed_after_signing_breaks_the_signature() {
    let dir = TempDir::new("sign-changed").unwrap();
    let mut copy = Held::write(&dir.path().join("copy.exe"), &program()).unwrap();
    let signer = Signer::new(&table()).unwrap();
    sign(&copy, signer.cert()).unwrap();
    let byte = copy.read(MOST).unwrap()[usize::try_from(CODE).unwrap()];
    copy.change(CODE, byte ^ 1).unwrap();
    assert_eq!(verdict(&copy).answer, TRUST_E_BAD_DIGEST);
}

#[test]
fn once_the_signer_is_gone_its_certificate_signs_nothing() {
    let dir = TempDir::new("sign-gone").unwrap();
    let bytes = program();
    let copy = Held::write(&dir.path().join("copy.exe"), &bytes).unwrap();
    let signer = Signer::new(&table()).unwrap();
    let cert = signer.cert().dup().unwrap();
    drop(signer);
    assert!(sign(&copy, &cert).is_err());
    assert!(
        copy.read(MOST).unwrap() == bytes,
        "the copy stayed unsigned"
    );
}

#[test]
fn the_copy_is_held_alone_and_goes_unless_it_takes_the_programs_place() {
    let dir = TempDir::new("sign-held").unwrap();
    let (program, path) = (dir.path().join("program.exe"), dir.path().join("copy.exe"));
    std::fs::write(&program, b"the simple program").unwrap();
    let copy = Held::write(&path, b"the signed copy").unwrap();
    let refused = std::fs::read(&path).unwrap_err();
    assert_eq!(
        refused.raw_os_error(),
        Some(ERROR_SHARING_VIOLATION.0.cast_signed())
    );
    let again = Held::write(&path, b"another").unwrap_err();
    assert_eq!(
        again.code(),
        ERROR_FILE_EXISTS.to_hresult(),
        "one there is kept"
    );
    drop(copy);
    assert!(!path.exists(), "an unplaced copy goes");
    Held::write(&path, b"the signed copy")
        .unwrap()
        .place(&program)
        .unwrap();
    assert_eq!(std::fs::read(&program).unwrap(), b"the signed copy");
    assert!(!path.exists(), "the copy took the program's place");
}

#[test]
fn a_running_program_is_not_read() {
    let dir = TempDir::new("sign-running").unwrap();
    let path = dir.path().join("running.exe");
    std::fs::write(&path, program()).unwrap();
    let mut run = Command::new(&path);
    run.args(["--ignored", "--exact", WAITER]);
    let mut child = run
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let code = read_program(&path, MOST).unwrap_err().code();
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
    assert_eq!(code, ERROR_SHARING_VIOLATION.to_hresult(), "it runs");
    assert!(read_program(&path, MOST).is_ok(), "read once it ended");
}

/// Waits until its input ends; a running copy of this file runs it.
#[test]
#[ignore = "only a copy run by `a_running_program_is_not_read` runs it"]
fn holds_until_its_input_ends() {
    let mut all = Vec::new();
    std::io::stdin().read_to_end(&mut all).unwrap();
}
