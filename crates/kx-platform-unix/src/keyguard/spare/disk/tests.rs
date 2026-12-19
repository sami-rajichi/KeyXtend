use super::*;
use crate::keyguard::spare::SpareTable;
use kx_test_support::tempdir::TempDir;
use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

/// The table the tests use, laid out as the shipped ones are.
fn table() -> SpareTable {
    toml::from_str("file = 'wrap.key'\ndraft = 'wrap.new'\ndir_mode = 0o700\nfile_mode = 0o600")
        .unwrap()
}

/// A spare in a data folder not made yet, inside a fresh temporary folder.
fn spare(label: &str) -> (TempDir, Spare, PathBuf) {
    let root = TempDir::new(label).unwrap();
    let data = root.path().join("data");
    let folder = data.join(GUARD_DIR);
    (root, Spare::new(data, table()), folder)
}

/// The permission bits of `path`, never through a link.
fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().mode() & 0o777
}

/// Sets `path`'s permission bits to `bits`.
fn chmod(path: &Path, bits: u32) {
    fs::set_permissions(path, Permissions::from_mode(bits)).unwrap();
}

#[test]
fn a_spare_is_made_once_private_and_read_back() {
    let (_root, spare, folder) = spare("spare-made");
    assert_eq!(spare.read(), Ok(None), "none before the first");
    let made = spare.kept_or_made().unwrap();
    assert_eq!(**spare.read().unwrap().unwrap(), **made);
    assert_eq!(**spare.kept_or_made().unwrap(), **made, "never made twice");
    assert_eq!(mode(&folder), 0o700);
    assert_eq!(mode(&folder.join("wrap.key")), 0o600);
    assert!(!folder.join("wrap.new").exists(), "no draft left");
}

#[test]
fn a_spare_others_may_read_is_refused_and_kept() {
    let (_root, spare, folder) = spare("spare-open");
    let made = spare.kept_or_made().unwrap();
    let file = folder.join("wrap.key");
    chmod(&file, 0o644);
    assert_eq!(spare.read().err(), Some(Fault::Other));
    assert_eq!(spare.kept_or_made().err(), Some(Fault::Other));
    assert_eq!(fs::read(&file).unwrap(), &made[..], "never replaced");
}

#[test]
fn a_spare_folder_others_may_open_is_refused() {
    let (_root, spare, folder) = spare("spare-dir");
    spare.kept_or_made().unwrap();
    chmod(&folder, 0o755);
    assert_eq!(spare.read().err(), Some(Fault::Other));
    assert_eq!(spare.kept_or_made().err(), Some(Fault::Other));
}

#[test]
fn a_link_in_place_of_the_spare_or_its_folder_is_refused() {
    let (root, spare, folder) = spare("spare-link");
    let elsewhere = root.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    chmod(&elsewhere, 0o700);
    fs::write(elsewhere.join("wrap.key"), [7; KEY_LEN]).unwrap();
    chmod(&elsewhere.join("wrap.key"), 0o600);
    fs::create_dir(spare.data.as_path()).unwrap();
    symlink(&elsewhere, &folder).unwrap();
    assert_eq!(spare.read().err(), Some(Fault::Other), "a linked folder");
    fs::remove_file(&folder).unwrap();
    fs::create_dir(&folder).unwrap();
    chmod(&folder, 0o700);
    symlink(elsewhere.join("wrap.key"), folder.join("wrap.key")).unwrap();
    assert_eq!(spare.read().err(), Some(Fault::Other), "a linked file");
    assert_eq!(spare.kept_or_made().err(), Some(Fault::Other));
}

#[test]
fn a_spare_of_the_wrong_length_is_refused_and_kept() {
    let (_root, spare, folder) = spare("spare-short");
    spare.kept_or_made().unwrap();
    let file = folder.join("wrap.key");
    fs::write(&file, b"short").unwrap();
    assert_eq!(spare.read().err(), Some(Fault::Other));
    assert_eq!(spare.kept_or_made().err(), Some(Fault::Other));
    assert_eq!(fs::read(&file).unwrap(), b"short", "never replaced");
}

#[test]
fn a_draft_left_by_a_stopped_run_gives_way_to_a_whole_spare() {
    let (_root, spare, folder) = spare("spare-draft");
    fs::create_dir_all(&folder).unwrap();
    chmod(&folder, 0o700);
    fs::write(folder.join("wrap.new"), b"half").unwrap();
    chmod(&folder.join("wrap.new"), 0o644);
    let made = spare.kept_or_made().unwrap();
    assert_eq!(**spare.read().unwrap().unwrap(), **made);
    assert_eq!(mode(&folder.join("wrap.key")), 0o600);
    assert!(!folder.join("wrap.new").exists());
}
