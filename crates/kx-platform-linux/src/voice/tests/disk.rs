//! The Linux disk on this machine: the home folder is listed with room, a file's SHA-256 matches its known value and
//! never goes through a link, dot names are hidden, and a guarded folder is its owner's alone.

use super::*;
use crate::voice::LinuxDisk;
use kx_module_api::ports::Fingerprint;
use kx_platform::models::Disk;
use std::io::ErrorKind;
use std::os::unix::fs::{PermissionsExt, symlink};

/// SHA-256 of `abc`, from FIPS 180-2's first example.
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn the_home_folder_leads_the_drives_with_room() {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let drives = LinuxDisk.drives();
    let first = drives.first().expect("the home folder");
    assert_eq!(first.root.expose().as_os_str(), home.as_os_str());
    assert!(first.free > 0);
}

#[test]
fn a_files_sha256_matches_and_a_link_a_folder_or_a_missing_file_is_refused() {
    let dir = TempDir::new("kx-print").unwrap();
    let file = dir.path().join("abc.bin");
    std::fs::write(&file, b"abc").unwrap();
    assert_eq!(
        Fingerprint::new(LinuxDisk.sha256(&file).unwrap()).hex(),
        ABC
    );
    let gone = LinuxDisk.sha256(&dir.path().join("gone.bin")).unwrap_err();
    assert_eq!(gone.kind(), ErrorKind::NotFound);
    let link = dir.path().join("link.bin");
    symlink(&file, &link).unwrap();
    assert!(LinuxDisk.sha256(&link).is_err(), "never through a link");
    let folder = LinuxDisk.sha256(dir.path()).unwrap_err();
    assert_eq!(folder.kind(), ErrorKind::InvalidInput);
}

#[test]
fn dot_names_are_hidden() {
    assert!(LinuxDisk.hidden(Path::new("/m/.cache")));
    assert!(!LinuxDisk.hidden(Path::new("/m/whisper-small.gguf")));
}

#[test]
fn a_guarded_folder_is_its_owners_alone_and_one_already_there_is_kept() {
    let dir = TempDir::new("kx-guard").unwrap();
    let folder = dir.path().join("models");
    LinuxDisk.make_guarded(&folder).unwrap();
    let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    let again = LinuxDisk.make_guarded(&folder).unwrap_err();
    assert_eq!(again.kind(), ErrorKind::AlreadyExists);
}
