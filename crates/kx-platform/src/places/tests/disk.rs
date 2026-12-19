//! Reads, writes and states: a read capped, a write that replaces the box in one step, a crash's leftovers swept, full
//! and missing places, and the data folder refused.

use super::*;
use crate::APP_DIR_NAME;
use kx_module_api::ports::PlaceError;

#[test]
fn a_read_gives_the_bytes_within_its_cap_alone() {
    let stand = Stand::new("places-read");
    let file = stand.make("box").join(box_file());
    let folder = stand.top.join("box");
    plant(&file, b"123", 1);
    let (places, _tree) = stand.places();
    assert_eq!(places.read(&file, 3), Ok(Redacted::new(b"123".to_vec())));
    assert_eq!(places.read(&file, 2), Err(PlaceError::TooLarge));
    assert_eq!(places.read(&folder, 9), Err(PlaceError::Io), "no file");
    let gone = folder.join("gone");
    assert_eq!(places.read(&gone, 9), Err(PlaceError::Missing));
    assert_eq!(places.modified(&file), Some(1000));
    assert_eq!(places.modified(&gone), None);
}

#[test]
fn a_write_replaces_the_box_and_sweeps_another_process_s_old_leftovers_alone() {
    let stand = Stand::new("places-write");
    let folder = stand.make("box");
    let (rules, me) = (shipped(), std::process::id());
    let other = me.wrapping_add(1);
    let at = |name: String| folder.join(name);
    let stale = at(rules.temp_name(other, 0));
    let fresh = at(rules.temp_name(other, 1));
    let mine = at(rules.temp_name(me, u64::MAX));
    let stranger = at("~notes.tmp".into());
    for old in [&stale, &mine, &stranger] {
        plant(old, b"half a box", 1);
    }
    fs::write(&fresh, b"half a box").unwrap();
    let (places, _tree) = stand.places();
    for bytes in [&b"first"[..], b"second"] {
        assert_eq!(places.write(&folder, bytes), Ok(()));
        assert_eq!(fs::read(folder.join(box_file())).unwrap(), bytes);
    }
    assert!(!stale.exists(), "a crash's leftover goes");
    assert_eq!(names(&folder).len(), 4, "the box and the three kept");
    for kept in [&fresh, &mine, &stranger] {
        assert!(kept.exists());
    }
}

#[test]
fn a_write_that_cannot_replace_the_box_leaves_no_temp_file() {
    let stand = Stand::new("places-failed");
    let folder = stand.make("box");
    // A folder in the box's place refuses the replacing rename, after the temp file is written.
    let held = stand.make(&format!("box/{}", box_file()));
    fs::write(held.join("x"), b"x").unwrap();
    let (places, _tree) = stand.places();
    assert!(places.write(&folder, b"new").is_err());
    assert_eq!(names(&folder), [box_file()]);
}

#[test]
fn a_full_place_takes_no_box_and_a_gone_one_is_missing() {
    let stand = Stand::new("places-full");
    let folder = stand.make("stick");
    let file = folder.join(box_file());
    plant(&file, b"old", 1);
    let (places, tree) = stand.places();
    tree.set_free(2);
    assert_eq!(places.state(&folder, 2), PlaceState::Ready);
    assert_eq!(places.state(&folder, 3), PlaceState::Full);
    assert_eq!(places.write(&folder, b"new"), Err(PlaceError::Full));
    assert_eq!(fs::read(&file).unwrap(), b"old");
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(places.state(&folder, 1), PlaceState::Missing);
    assert_eq!(places.write(&folder, b"x"), Err(PlaceError::Missing));
    assert_eq!(places.files(&folder, "x"), Err(PlaceError::Missing));
}

#[test]
fn the_data_folder_is_refused_above_below_and_in_any_case() {
    let stand = Stand::new("places-data");
    let data = stand.data();
    let child = stand.make(&format!("data/{APP_DIR_NAME}/vault"));
    let sibling = stand.make("data/other");
    #[allow(unused_mut, reason = "Only Unix adds its link.")]
    let mut refused = vec![
        data.clone(),
        data.parent().unwrap().to_path_buf(),
        child.clone(),
        child.join(".."),
    ];
    #[cfg(unix)]
    {
        let link = stand.top.join("link");
        std::os::unix::fs::symlink(&child, &link).unwrap();
        refused.push(link);
    }
    let (places, _tree) = stand.places();
    for folder in &refused {
        assert_eq!(places.write(folder, b"x"), Err(PlaceError::Refused));
        assert_eq!(places.state(folder, 0), PlaceState::Refused);
    }
    assert!(names(&child).is_empty(), "nothing written");
    let upper: PathBuf = data.to_string_lossy().to_uppercase().into();
    assert_eq!(places.state(&upper, 0), PlaceState::Refused, "any case");
    assert_eq!(places.state(&sibling, 0), PlaceState::Ready);
}
