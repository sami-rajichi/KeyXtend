use super::*;

/// A mount table as Linux writes it: the root, a home over it, a USB stick with a space in its name, a bind mount over
/// another, and a line too short to have a mount point.
const MOUNTS: &[u8] = b"\
22 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw
23 22 259:3 / /home rw,relatime shared:2 - ext4 /dev/nvme0n1p3 rw
24 22 0:21 / /proc rw,nosuid shared:5 - proc proc rw
41 23 8:17 / /media/alex/MY\\040STICK rw,nosuid shared:30 - vfat /dev/sdb1 rw
42 22 259:3 /data /srv rw,relatime shared:2 - ext4 /dev/nvme0n1p3 rw
43 22 0:50 / /srv rw,relatime shared:31 - tmpfs tmpfs rw
44 22
";

/// The shipped table, which must parse.
fn shipped() -> &'static Table {
    SHIPPED.as_ref().unwrap()
}

/// The mount point that holds `path` in `MOUNTS`.
fn holder(path: &str) -> Option<String> {
    let points = shipped().points(MOUNTS);
    pick(&points, path.as_bytes()).map(|p| String::from_utf8_lossy(p).into_owned())
}

#[test]
fn the_table_reads_each_lines_mount_point_with_its_escapes_decoded() {
    let points = shipped().points(MOUNTS);
    let want: [&[u8]; 6] = [
        b"/",
        b"/home",
        b"/proc",
        b"/media/alex/MY STICK",
        b"/srv",
        b"/srv",
    ];
    assert_eq!(points, want.map(<[u8]>::to_vec));
}

#[test]
fn a_folder_takes_the_longest_mount_point_that_holds_it() {
    assert_eq!(holder("/home/alex/.local/share").as_deref(), Some("/home"));
    assert_eq!(holder("/home").as_deref(), Some("/home"));
    assert_eq!(
        holder("/homework").as_deref(),
        Some("/"),
        "not inside /home"
    );
    assert_eq!(
        holder("/media/alex/MY STICK/x").as_deref(),
        Some("/media/alex/MY STICK")
    );
    assert_eq!(holder("/").as_deref(), Some("/"));
    assert_eq!(holder("relative"), None);
}

#[test]
fn the_later_of_two_mounts_on_one_point_wins() {
    let points = shipped().points(MOUNTS);
    let got = pick(&points, b"/srv/www").unwrap();
    assert!(
        std::ptr::eq(got, points[5].as_slice()),
        "the tmpfs over the bind"
    );
}

#[test]
fn an_escape_takes_three_octal_digits_and_anything_else_stays() {
    let table = shipped();
    assert_eq!(table.unescape(b"a\\134b\\011c"), b"a\\b\tc");
    for odd in [&b"\\"[..], b"\\04", b"\\048", b"\\400", b"\\+12", b"end\\"] {
        assert_eq!(table.unescape(odd), odd, "{odd:?}");
    }
}

proptest::proptest! {
    #[test]
    fn any_bytes_read_without_panic(text in proptest::collection::vec(0u8.., 0..96), path in r"\PC{0,16}") {
        let points = shipped().points(&text);
        let _ = pick(&points, path.as_bytes());
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::super::LinuxDiskRoom;
    use kx_crypto::DiskRoom;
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
        let real = std::fs::canonicalize(dir.path()).unwrap();
        assert!(real.starts_with(&drive), "{drive}");
        assert_eq!(LinuxDiskRoom.drive(std::path::Path::new("/")).unwrap(), "/");
    }

    #[test]
    fn a_missing_folder_reads_as_an_error() {
        let dir = TempDir::new("disk-gone").unwrap();
        let gone = dir.path().join("gone");
        assert!(LinuxDiskRoom.free(&gone).is_err());
        assert!(LinuxDiskRoom.drive(&gone).is_err());
    }
}
