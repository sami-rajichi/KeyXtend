use super::*;

/// A list with a root, a stick, a camera a program serves, a hand-made disk, a share, and a disk elsewhere.
const LIST: &[u8] = b"\
22 1 259:2 / / rw - ext4 /dev/nvme0n1p2 rw
23 22 8:17 / /media/alex/STICK rw - vfat /dev/sdb1 rw
24 22 0:41 / /run/media/alex/camera rw - fuse.gphoto gphoto rw
25 22 8:3 / /mnt/data rw - ext4 /dev/sda3 rw
26 22 0:40 / /mnt/share rw - cifs //server/share rw
27 22 8:4 / /srv/disk rw - ext4 /dev/sda4 rw
28 22 0:42 / /media rw - tmpfs tmpfs rw
29 22 8:18 / /media/alex/STICK rw - exfat /dev/sdc1 rw
";

fn table() -> &'static Table {
    SHIPPED.as_ref().expect("the shipped places table reads")
}

/// Each drive's kind, whether it is served from elsewhere, its root and its label.
fn told(drives: &[Drive]) -> Vec<(PlaceKind, bool, &str, &str)> {
    let one = |d: &'_ Drive| (d.kind, d.remote);
    let text = drives
        .iter()
        .map(|d| (one(d), d.root.to_str().unwrap(), d.label.as_str()));
    text.map(|((kind, remote), root, label)| (kind, remote, root, label))
        .collect()
}

#[test]
fn home_leads_then_sticks_then_disks_and_the_root_ends_the_list() {
    let drives = table().drives(Some(Path::new("/home/alex")), &Mounts::of(LIST));
    let want = [
        (PlaceKind::Folder, false, "/home/alex", "alex"),
        (PlaceKind::Removable, false, "/media/alex/STICK", "STICK"),
        (
            PlaceKind::Removable,
            true,
            "/run/media/alex/camera",
            "camera",
        ),
        (PlaceKind::Drive, false, "/mnt/data", "data"),
        (PlaceKind::Drive, true, "/mnt/share", "share"),
        (PlaceKind::Drive, false, "/", "/"),
    ];
    assert_eq!(told(&drives), want);
}

#[test]
fn without_a_home_or_a_list_the_root_alone_is_there() {
    let drives = table().drives(None, &Mounts::default());
    assert_eq!(told(&drives), [(PlaceKind::Drive, false, "/", "/")]);
}

#[test]
fn each_cloud_folder_has_one_base_and_plain_names_and_the_lists_are_full() {
    let t = table();
    assert!(!t.cloud.is_empty() && t.cloud.iter().all(Cloud::valid));
    let parents = t.removable.iter().chain(&t.fixed);
    assert!(parents.clone().all(|p| p.starts_with('/')));
    assert!(!t.removable.is_empty() && !t.fixed.is_empty());
}

#[test]
fn large_files_go_home_or_on_a_local_disk_mounted_by_hand_never_a_stick_a_share_or_the_root() {
    let all = table().drives(Some(Path::new("/home/alex")), &Mounts::of(LIST));
    let want = [
        (PlaceKind::Folder, false, "/home/alex", "alex"),
        (PlaceKind::Drive, false, "/mnt/data", "data"),
    ];
    assert_eq!(told(&local(all)), want);
}
