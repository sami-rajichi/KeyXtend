//! The folders the one-copy check trusts, and links planted where its files go.

use super::*;
use std::os::unix::fs::symlink;

/// A file outside the app's folder that a planted link names, holding `text`.
fn victim(root: &TempDir, text: &str) -> PathBuf {
    let path = root.path().join("victim");
    fs::write(&path, text).unwrap();
    path
}

/// Makes the app's folder in `paths`, ours alone.
fn private_folder(paths: &Paths) {
    fs::create_dir(folder(paths)).unwrap();
    fs::set_permissions(folder(paths), fs::Permissions::from_mode(0o700)).unwrap();
}

/// True when copies in `root` run unchecked: each claims beside the other, and none hears or reaches another.
fn unchecked(root: &TempDir) -> bool {
    let (first, second) = (instance(root), instance(root));
    let Ok(mut claim) = first.claim() else {
        return false;
    };
    let (on, _rx) = channel();
    second.claim().is_ok()
        && matches!(claim.listen(on), Err(UiError::Refused(_)))
        && second.send(Command::Show).is_err()
}

#[test]
fn a_runtime_folder_others_may_write_in_runs_unchecked() {
    for open in [0o770, 0o707, 0o1777] {
        let root = runtime("instance-root");
        fs::set_permissions(root.path(), fs::Permissions::from_mode(open)).unwrap();
        assert!(unchecked(&root), "{open:o}");
    }
}

#[test]
fn a_runtime_folder_others_may_only_read_is_used() {
    let root = runtime("instance-root-read");
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o755)).unwrap();
    let claim = instance(&root).claim().unwrap();
    assert!(matches!(instance(&root).claim(), Err(Running)));
    drop(claim);
}

#[test]
fn an_app_folder_that_is_a_link_is_never_followed() {
    let root = runtime("instance-link-folder");
    let elsewhere = root.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).unwrap();
    symlink(&elsewhere, folder(&paths(&root))).unwrap();
    assert!(unchecked(&root));
    assert_eq!(
        fs::read_dir(&elsewhere).unwrap().count(),
        0,
        "nothing made there"
    );
}

#[test]
fn a_lock_file_that_is_a_link_is_never_followed() {
    let root = runtime("instance-link-lock");
    let paths = paths(&root);
    private_folder(&paths);
    let target = victim(&root, "keep");
    symlink(&target, file(&paths, &shipped().lock)).unwrap();
    assert!(unchecked(&root));
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
}

#[test]
fn an_ending_mark_that_is_a_link_is_never_written() {
    let root = runtime("instance-link-mark");
    let paths = paths(&root);
    let mut claim = instance(&root).claim().unwrap();
    let target = victim(&root, "keep");
    symlink(&target, ending(&paths)).unwrap();
    claim.deafen();
    assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
    drop(claim);
    assert!(ending(&paths).is_symlink(), "a mark it never wrote stays");
}

#[test]
fn an_ending_mark_that_is_a_link_is_never_read() {
    let root = runtime("instance-link-read");
    let mut child = waiting_child();
    let paths = paths(&root);
    private_folder(&paths);
    let target = victim(&root, &format!("{}\n", child.id()));
    symlink(&target, ending(&paths)).unwrap();
    assert_eq!(instance(&root).end_stuck(WAIT), Err(UiError::NoWindow));
    assert!(child.try_wait().unwrap().is_none(), "still running");
    child.kill().unwrap();
    let _ = child.wait();
}
