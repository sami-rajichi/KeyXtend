//! Filling a stage: emptied only when these tools made it, and gone again after a refusal.

use super::super::*;
use crate::test_support::TempDir;

#[test]
fn a_missing_source_names_the_file() {
    let dir = TempDir::new("copy-missing");
    let from = dir.path().join("Qt6Missing.dll");
    let files = [Copy {
        from,
        to: PathBuf::from("Qt6Missing.dll"),
    }];
    let err = copy(&dir.path().join("stage"), &files).unwrap_err();
    assert!(err.to_string().contains("Qt6Missing.dll"), "{err}");
}

/// A temp folder with one source file `a.dll` and the stage path, not yet made.
fn fill_case(label: &str) -> (TempDir, PathBuf, [Copy; 1]) {
    let dir = TempDir::new(label);
    let from = dir.path().join("a.dll");
    std::fs::write(&from, b"abc").unwrap();
    let stage = dir.path().join("stage");
    let files = [Copy {
        from,
        to: PathBuf::from("a.dll"),
    }];
    (dir, stage, files)
}

/// A summary of `files` files of `bytes` bytes each way, with no packs.
fn summary(files: usize, bytes: u64) -> check::Summary {
    let deflated = bytes;
    check::Summary {
        files,
        size: check::Size { bytes, deflated },
        ..check::Summary::default()
    }
}

#[test]
fn a_passing_stage_stays() {
    let (_dir, stage, files) = fill_case("fill-pass");
    let done = fill(&stage, &files, |_| Ok(summary(1, 3)));
    assert_eq!(done, Ok(summary(1, 3)));
    assert!(stage.join("a.dll").is_file());
}

#[test]
fn a_stage_made_before_is_emptied_first() {
    let (dir, stage, files) = fill_case("fill-again");
    let old = [Copy {
        from: dir.path().join("a.dll"),
        to: Path::new("sub").join("old.dll"),
    }];
    fill(&stage, &old, |_| Ok(())).unwrap();
    fill(&stage, &files, |_| Ok(())).unwrap();
    assert_eq!(paths::files(&stage), Ok(vec![PathBuf::from("a.dll")]));
    assert_eq!(std::fs::read(stage.join("a.dll")).unwrap(), b"abc");
}

#[test]
fn a_folder_these_tools_did_not_fill_stays_and_stops_the_stage() {
    let (_dir, stage, files) = fill_case("fill-foreign");
    std::fs::create_dir_all(&stage).unwrap();
    let letter = stage.join("letter.txt");
    std::fs::write(&letter, b"mine").unwrap();
    let err = fill(&stage, &files, |_| Ok(())).unwrap_err();
    assert_eq!(err, DevError::Foreign(paths::text(&letter)));
    assert_eq!(paths::files(&stage), Ok(vec![PathBuf::from("letter.txt")]));
}

#[test]
fn a_refused_stage_is_removed_and_says_so() {
    let (_dir, stage, files) = fill_case("fill-refused");
    let banned = DevError::Stage(StageError::Banned("tls/x.dll".to_string()));
    let err = fill(&stage, &files, |_| Err::<(), _>(banned.clone())).unwrap_err();
    assert_eq!(err, DevError::StageRemoved(Box::new(banned)));
    assert!(err.to_string().contains("removed"), "{err}");
    assert!(!stage.exists());
}

#[test]
fn a_failed_copy_leaves_no_stage() {
    let (dir, stage, _) = fill_case("fill-copy");
    let from = dir.path().join("missing.dll");
    let files = [Copy {
        from,
        to: PathBuf::from("missing.dll"),
    }];
    let err = fill(&stage, &files, |_| Ok(summary(0, 0))).unwrap_err();
    assert!(matches!(err, DevError::StageRemoved(_)), "{err}");
    assert!(!stage.exists());
}
