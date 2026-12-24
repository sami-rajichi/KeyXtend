use super::*;
use crate::test_support::{TempDir, make_dir_link};

/// A folder this tool made, holding `a.dll` and `sub/b.dll`.
fn made(label: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(label);
    let folder = dir.path().join("stage");
    let names = [PathBuf::from("a.dll"), Path::new("sub").join("b.dll")];
    begin(&folder, names.iter()).unwrap();
    std::fs::create_dir_all(folder.join("sub")).unwrap();
    for name in names {
        std::fs::write(folder.join(name), b"x").unwrap();
    }
    (dir, folder)
}

#[test]
fn a_folder_this_tool_made_goes_with_its_list() {
    let (dir, folder) = made("own-made");
    assert_eq!(clear(&folder), Ok(()));
    assert_eq!(paths::files(dir.path()), Ok(Vec::new()));
    assert!(!folder.exists());
}

#[test]
fn a_folder_an_earlier_stop_left_half_filled_goes_too() {
    let (_dir, folder) = made("own-half");
    std::fs::remove_file(folder.join("a.dll")).unwrap();
    assert_eq!(clear(&folder), Ok(()));
    assert!(!folder.exists());
}

#[test]
fn a_missing_or_empty_folder_needs_no_list() {
    let dir = TempDir::new("own-empty");
    assert_eq!(clear(&dir.path().join("none")), Ok(()));
    let empty = dir.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    assert_eq!(clear(&empty), Ok(()));
}

#[test]
fn a_folder_without_a_list_stays_whole() {
    let dir = TempDir::new("own-foreign");
    let letter = dir.path().join("stage").join("letter.txt");
    std::fs::create_dir(dir.path().join("stage")).unwrap();
    std::fs::write(&letter, b"mine").unwrap();
    let refused = DevError::Foreign(paths::text(&letter));
    let folder = dir.path().join("stage");
    assert_eq!(clear(&folder), Err(refused.clone()));
    assert_eq!(begin(&folder, std::iter::empty()), Err(refused));
    assert_eq!(std::fs::read(&letter).unwrap(), b"mine");
    assert_eq!(clear(&folder), clear(&folder), "a refusal writes no list");
}

#[test]
fn one_file_this_tool_did_not_write_keeps_the_whole_folder() {
    let (_dir, folder) = made("own-mixed");
    let note = folder.join("sub").join("note.txt");
    std::fs::write(&note, b"mine").unwrap();
    assert_eq!(clear(&folder), Err(DevError::Foreign(paths::text(&note))));
    assert!(folder.join("a.dll").is_file() && note.is_file());
}

#[test]
fn a_link_is_never_followed() {
    let (dir, folder) = made("own-link");
    let outside = dir.path().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("a.dll"), b"mine").unwrap();
    let inner = folder.join("linked");
    make_dir_link(&inner, &outside);
    assert_eq!(clear(&folder), Err(DevError::Link(paths::text(&inner))));
    let whole = dir.path().join("whole");
    make_dir_link(&whole, &outside);
    std::fs::copy(list(&folder), list(&whole)).unwrap();
    assert_eq!(clear(&whole), Err(DevError::Link(paths::text(&whole))));
    assert_eq!(std::fs::read(outside.join("a.dll")).unwrap(), b"mine");
}

#[test]
fn a_file_in_the_folders_place_stays() {
    let dir = TempDir::new("own-file");
    let place = dir.path().join("stage");
    std::fs::write(&place, b"mine").unwrap();
    assert_eq!(clear(&place), Err(DevError::Foreign(paths::text(&place))));
    assert!(place.is_file());
}

#[test]
fn the_refusal_is_one_plain_line() {
    let text = DevError::Foreign("x".to_string()).to_string();
    assert!(text.contains("nothing was deleted"), "{text}");
    assert!(!text.contains('\n'), "{text}");
}

#[test]
fn files_added_later_go_with_the_folder_once() {
    let (_dir, folder) = made("own-add");
    let added = [Path::new("w").join("c.yaml"), PathBuf::from("a.dll")];
    add(&folder, added.iter()).unwrap();
    add(&folder, added.iter()).unwrap();
    let listed = std::fs::read_to_string(list(&folder)).unwrap();
    assert_eq!(
        listed
            .split(END)
            .filter(|n| *n == paths::text(&added[0]))
            .count(),
        1
    );
    std::fs::create_dir_all(folder.join("w")).unwrap();
    std::fs::write(folder.join(&added[0]), b"x").unwrap();
    assert_eq!(clear(&folder), Ok(()));
    assert!(!folder.exists());
}

#[test]
fn a_list_that_does_not_read_is_never_overwritten() {
    let (_dir, folder) = made("own-add-bad");
    std::fs::write(list(&folder), [0xff, 0xfe]).unwrap();
    let added = [PathBuf::from("c.yaml")];
    assert!(add(&folder, added.iter()).is_err());
    assert_eq!(std::fs::read(list(&folder)).unwrap(), [0xff, 0xfe]);
}
