use super::*;

/// A list as Linux writes it: the root, a home over it, a USB stick with a space in its name, a bind mount over another,
/// a share with a local disk inside, a program's disk, and a line too short to have a mount point.
const LIST: &[u8] = b"\
22 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw
23 22 259:3 / /home rw,relatime shared:2 - ext4 /dev/nvme0n1p3 rw
24 22 0:21 / /proc rw,nosuid shared:5 - proc proc rw
41 23 8:17 / /media/alex/MY\\040STICK rw,nosuid shared:30 - vfat /dev/sdb1 rw
42 22 259:3 /data /srv rw,relatime shared:2 - ext4 /dev/nvme0n1p3 rw
43 22 0:50 / /srv rw,relatime shared:31 - nfs4 server:/ rw
44 22 0:40 / /mnt/share rw shared:9 master:2 - cifs //server/share rw
45 44 8:3 / /mnt/share/local rw - ext4 /dev/sda3 rw
46 23 0:41 / /home/alex/my\\040phone rw - fuse.sshfs alex@host:/ rw
47 22
";

/// The shipped table, which must parse.
fn shipped() -> &'static Table {
    SHIPPED.as_ref().unwrap()
}

/// The mount point that holds `path` in `LIST`.
fn holder(path: &str) -> Option<String> {
    let mounts = shipped().parse(LIST);
    let held = mounts.holding(Path::new(path))?;
    Some(String::from_utf8_lossy(&held.point).into_owned())
}

#[test]
fn each_line_s_mount_point_comes_with_its_escapes_decoded() {
    let mounts = shipped().parse(LIST);
    assert_eq!(mounts.0.len(), 9);
    assert_eq!(mounts.0[3].point, b"/media/alex/MY STICK");
}

#[test]
fn a_path_takes_the_longest_mount_point_that_holds_it() {
    let cases = [
        ("/home/alex/.local/share", "/home"),
        ("/home", "/home"),
        ("/homework", "/"),
        ("/media/alex/MY STICK/x", "/media/alex/MY STICK"),
        ("/", "/"),
    ];
    for (path, want) in cases {
        assert_eq!(holder(path).as_deref(), Some(want), "{path}");
    }
    assert_eq!(holder("relative"), None);
}

#[test]
fn only_paths_on_a_served_disk_are_away_and_the_later_of_two_mounts_wins() {
    let mounts = shipped().parse(LIST);
    for near in ["/", "/home/alex/a.txt", "/mnt/shared", "/mnt/share/local/b"] {
        assert!(!mounts.away(Path::new(near)), "{near}");
    }
    let away = [
        "/mnt/share",
        "/mnt/share/a",
        "/home/alex/my phone/c",
        "/srv/x",
    ];
    for path in away {
        assert!(mounts.away(Path::new(path)), "{path}");
    }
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
        let _ = shipped().parse(&text).away(Path::new(&path));
    }
}
