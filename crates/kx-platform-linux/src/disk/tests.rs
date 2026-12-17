use super::*;
use kx_test_support::tempdir::TempDir;

#[test]
fn a_folder_has_free_bytes_on_its_drive() {
    let dir = TempDir::new("disk-free").unwrap();
    assert!(LinuxDiskRoom.free(dir.path()).unwrap() > 0);
}

#[test]
fn a_folder_names_the_mount_point_it_sits_under() {
    let dir = TempDir::new("disk-name").unwrap();
    let drive = LinuxDiskRoom.drive(dir.path()).unwrap();
    let real = fs::canonicalize(dir.path()).unwrap();
    assert!(real.starts_with(&drive), "{drive}");
    assert_eq!(LinuxDiskRoom.drive(Path::new("/")).unwrap(), "/");
}

#[test]
fn a_missing_folder_reads_as_an_error() {
    let dir = TempDir::new("disk-gone").unwrap();
    let gone = dir.path().join("gone");
    assert!(LinuxDiskRoom.free(&gone).is_err());
    assert!(LinuxDiskRoom.drive(&gone).is_err());
}
