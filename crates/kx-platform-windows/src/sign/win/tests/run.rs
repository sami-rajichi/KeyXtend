//! A whole run with Windows' real crypto over a list in memory, in a folder of its own. With no trusted list behind
//! it, Windows refuses the root at the check, so the run takes everything back: the program the installer brought
//! stays, and no copy, certificate or key is left.

use super::super::held::Held;
use super::super::store::Store;
use super::super::{Machine, Signer, seal};
use super::table;
use crate::sign::{Fault, Pc, sign};
use crate::uiaccess::switch::{self, OURS};
use kx_test_support::tempdir::TempDir;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::CERT_E_UNTRUSTEDROOT;
use windows::Win32::Security::Cryptography::{
    CERT_FRIENDLY_NAME_PROP_ID, CertSetCertificateContextProperty,
};
use windows::Win32::System::LibraryLoader::{
    BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW,
};
use windows::Win32::UI::Shell::IsUserAnAdmin;
use windows::core::{HSTRING, PCWSTR};

/// A manifest's resource type, a program's own id, and American English.
const MANIFEST: u16 = 24;
const OWN: u16 = 1;
const ENGLISH: u16 = 1033;

/// A resource's number where Windows takes a name.
fn number(id: u16) -> PCWSTR {
    PCWSTR(std::ptr::without_provenance(usize::from(id)))
}

/// A real program as our build makes it: this test's own file, which pins its folders as the switch's text is in it,
/// with our manifest in place of any resource.
fn real_program(dir: &Path) -> Vec<u8> {
    let base = dir.join("base.exe");
    std::fs::copy(std::env::current_exe().unwrap(), &base).unwrap();
    let (data, len) = (OURS.as_ptr().cast(), u32::try_from(OURS.len()).unwrap());
    // SAFETY: the handle is used and ended here, and the manifest outlives each call.
    unsafe {
        let update = BeginUpdateResourceW(&HSTRING::from(base.as_path()), true).unwrap();
        UpdateResourceW(
            update,
            number(MANIFEST),
            number(OWN),
            ENGLISH,
            Some(data),
            len,
        )
        .unwrap();
        EndUpdateResourceW(update, false).unwrap();
    }
    let bytes = std::fs::read(&base).unwrap();
    std::fs::remove_file(base).unwrap();
    bytes
}

#[test]
fn a_run_here_stops_at_the_untrusted_root_and_leaves_nothing_of_itself() {
    let t = table();
    let dir = TempDir::new("sign-run").unwrap();
    let (program, copy) = (
        dir.path().join(&t.files.program),
        dir.path().join(&t.files.copy),
    );
    let simple = real_program(dir.path());
    std::fs::write(&program, &simple).unwrap();
    std::fs::write(&copy, b"a copy a stop left").unwrap();
    let mut pc = Machine::over(t.clone(), Store::memory().unwrap());
    let ended = sign(&mut pc, dir.path(), &t);
    assert_eq!(ended, Err(Fault::Check(CERT_E_UNTRUSTEDROOT.0)));
    assert!(
        std::fs::read(&program).unwrap() == simple,
        "the program stayed"
    );
    assert!(!copy.exists(), "neither the left copy nor this run's stays");
    assert!(
        pc.store().unwrap().ours(&t.certificate).unwrap().is_empty(),
        "no certificate stays"
    );
}

#[test]
fn a_missing_program_is_told_apart() {
    let t = table();
    let dir = TempDir::new("sign-missing").unwrap();
    let mut pc = Machine::over(t.clone(), Store::memory().unwrap());
    assert_eq!(sign(&mut pc, dir.path(), &t), Err(Fault::Missing));
}

#[test]
fn only_a_folder_below_program_files_counts_wherever_windows_keeps_it() {
    let pc = Machine::over(table(), Store::memory().unwrap());
    let root = PathBuf::from(std::env::var_os("ProgramFiles").unwrap());
    let below = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .unwrap();
    let real = std::fs::canonicalize(below.path()).unwrap();
    assert_eq!(pc.protected(&below.path()), Ok(real));
    assert_eq!(pc.protected(&root), Err(Fault::Folder), "the root itself");
    let dir = TempDir::new("sign-folder").unwrap();
    assert_eq!(pc.protected(dir.path()), Err(Fault::Folder));
    assert_eq!(
        pc.protected(&root.join("no such folder")),
        Err(Fault::Folder)
    );
}

#[test]
fn an_administrator_is_told_as_windows_tells_it() {
    let pc = Machine::over(table(), Store::memory().unwrap());
    // SAFETY: a plain question about this process.
    let admin = unsafe { IsUserAnAdmin() }.as_bool();
    assert_eq!(pc.admin().is_ok(), admin);
}

#[test]
fn the_switched_and_signed_copy_asks_for_ui_access_under_our_signature() {
    let dir = TempDir::new("sign-switched").unwrap();
    let mut bytes = real_program(dir.path());
    switch::turn_on(&mut bytes).unwrap();
    let copy = Held::write(&dir.path().join("copy.exe"), &bytes).unwrap();
    let signer = Signer::new(&table()).unwrap();
    seal::sign(&copy, signer.cert()).unwrap();
    assert_eq!(switch::asks(&copy.read(1 << 30).unwrap()), Ok(true));
    assert_eq!(
        seal::verdict(&copy).signer.as_deref(),
        Some(signer.cert().bytes())
    );
}

#[test]
fn a_run_dropped_midway_takes_back_its_certificate_copy_and_key() {
    let t = table();
    let dir = TempDir::new("sign-drop").unwrap();
    let copy = dir.path().join(&t.files.copy);
    let list = Store::memory().unwrap();
    let mut pc = Machine::over(t.clone(), list.share());
    pc.make().unwrap();
    pc.trust().unwrap();
    pc.copy(&copy, b"a copy being signed").unwrap();
    let cert = pc.cert().unwrap().dup().unwrap();
    assert!(list.find(&cert).unwrap().is_some() && copy.exists());
    drop(pc);
    assert!(list.find(&cert).unwrap().is_none(), "no certificate stays");
    assert!(!copy.exists(), "no copy stays");
}

#[test]
fn a_certificate_left_without_its_mark_still_goes_when_the_run_ends() {
    let t = table();
    let list = Store::memory().unwrap();
    let mut pc = Machine::over(t.clone(), list.share());
    pc.make().unwrap();
    let cert = pc.cert().unwrap().dup().unwrap();
    // As if marking failed and so did taking it out: the run's trust step then failed.
    list.trust(&cert, &t.certificate).unwrap();
    let held = list.find(&cert).unwrap().unwrap();
    // SAFETY: the context is live; no value takes the mark away.
    unsafe {
        CertSetCertificateContextProperty(held.context(), CERT_FRIENDLY_NAME_PROP_ID, 0, None)
    }
    .unwrap();
    assert!(
        list.ours(&t.certificate).unwrap().is_empty(),
        "a removal cannot find it"
    );
    drop(pc);
    assert!(
        list.find(&cert).unwrap().is_none(),
        "the run takes it out by its bytes"
    );
}
