//! The folder list and the find: what shows, A to Z ignoring case, never through a link, within the rules' limits.

use super::*;
use kx_module_api::ports::Found;

/// The shipped rules with the limits `listed` and `subfolders`.
fn limits(listed: usize, subfolders: usize) -> Rules {
    let mut rules = shipped().clone();
    (rules.max_listed, rules.max_subfolders) = (listed, subfolders);
    rules
}

#[test]
fn folders_and_files_list_a_to_z_without_those_that_hide() {
    let stand = Stand::new("places-lists");
    let top = stand.make("drive");
    for name in ["b", "A", "c/d", ".hidden"] {
        stand.make(&format!("drive/{name}"));
    }
    for name in ["x.kdbx", "B.KDBX", "a.txt", ".h.kdbx"] {
        fs::write(top.join(name), b"x").unwrap();
    }
    stand.make("drive/folder.kdbx");
    let (places, _tree) = stand.places();
    let item = |kind, name: &str| place(kind, name, &top.join(name));
    let folders = ["A", "b", "c", "folder.kdbx"].map(|n| item(PlaceKind::Folder, n));
    assert_eq!(places.folders(Some(&top)), Ok(folders.to_vec()));
    let files = ["B.KDBX", "x.kdbx"].map(|n| item(PlaceKind::File, n));
    assert_eq!(places.files(&top, "kdbx"), Ok(files.to_vec()));
}

#[cfg(unix)]
#[test]
fn a_link_is_neither_listed_nor_searched() {
    let mut stand = Stand::new("places-links");
    let stick = stand.add_drive(PlaceKind::Removable, "stick", false);
    let away = stand.make("elsewhere");
    plant(&away.join(box_file()), &boxed(b"x"), 1);
    std::os::unix::fs::symlink(&away, stick.join("link")).unwrap();
    let file = stick.join(box_file());
    std::os::unix::fs::symlink(away.join(box_file()), file).unwrap();
    let (places, _tree) = stand.places();
    assert_eq!(places.folders(Some(&stick)), Ok(Vec::new()));
    assert_eq!(places.files(&stick, "kxbox"), Ok(Vec::new()));
    assert_eq!(places.find(), []);
}

#[test]
fn a_find_takes_marked_boxes_one_level_down_newest_first() {
    let mut stand = Stand::new("places-find");
    let stick = stand.add_drive(PlaceKind::Removable, "stick", false);
    let ours = stick.join(box_file());
    let copy = stick.join("sub").join("keyxtend backup (1).kxbox");
    plant(&ours, &boxed(b"old"), 1);
    plant(&copy, &boxed(b"new"), 2);
    plant(&stick.join("keyxtend.kxbox"), b"no mark", 3);
    plant(&stick.join("Backup.kxbox"), &boxed(b"x"), 3);
    plant(&stick.join("a/b").join(box_file()), &boxed(b"x"), 3);
    let (places, _tree) = stand.places();
    let found = |path: &Path, secs: i64| Found {
        place: place(PlaceKind::Removable, "stick", &stick),
        path: Redacted::new(path.to_path_buf()),
        modified_ms: secs * 1000,
    };
    assert_eq!(places.find(), [found(&copy, 2), found(&ours, 1)]);
}

#[test]
fn the_list_and_the_find_each_stop_at_their_own_limit() {
    let stand = Stand::new("places-limits");
    let top = stand.make("drive");
    for name in ["a", "b", "c"] {
        plant(&top.join(name).join(box_file()), &boxed(b"x"), 1);
        fs::write(top.join(format!("{name}.kdbx")), b"x").unwrap();
    }
    let (host, at) = (stand::StandHost::default(), |n| limits(n, 1));
    let folders = list::folders(&host, &top, &at(2)).unwrap();
    let files = list::files(&host, &top, "kdbx", &at(2)).unwrap();
    assert_eq!((folders.len(), files.len()), (2, 2));
    let here = place(PlaceKind::Folder, "drive", &top);
    assert_eq!(list::boxes(&host, &here, &limits(1, 2)).len(), 2);
}
