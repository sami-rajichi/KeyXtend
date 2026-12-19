//! The restore token's file on a real file system: owner-only, replaced and removed, and never read or written through a
//! link or in a folder others may write in; and the `kx-wayland` thread's waits, bounded and ended with the last handle.

use super::{UUID, table};
use crate::wayland::eis::{Woke, woke};
use crate::wayland::token::{keep, load};
use crate::wayland::wait::{unless_closed, within};
use kx_test_support::tempdir::TempDir;
use std::fs;
use std::future::{pending, ready};
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Another token, as the portal gives at each start.
const NEXT: &str = "0a1b2c3d-4e5f-4061-8273-94a5b6c7d8e9";

/// A fresh data folder of ours, 0700.
fn folder(label: &str) -> TempDir {
    let dir = TempDir::new(label).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

fn file(dir: &Path) -> PathBuf {
    dir.join(&table().token.file)
}

fn loaded(dir: &Path) -> Option<String> {
    load(dir, &table().token).map(|w| w.expose().clone())
}

#[test]
fn a_kept_token_reads_back_owner_only_and_the_next_replaces_it() {
    let dir = folder("token-kept");
    let t = &table().token;
    keep(dir.path(), Some(UUID), t).unwrap();
    assert_eq!(loaded(dir.path()).as_deref(), Some(UUID));
    let mode = fs::metadata(file(dir.path())).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, t.mode);
    keep(dir.path(), Some(NEXT), t).unwrap();
    assert_eq!(loaded(dir.path()).as_deref(), Some(NEXT), "single use");
}

#[test]
fn no_token_or_one_that_is_not_a_token_removes_the_file() {
    let dir = folder("token-gone");
    let t = &table().token;
    keep(dir.path(), Some(UUID), t).unwrap();
    keep(dir.path(), None, t).unwrap();
    assert!(!file(dir.path()).exists());
    keep(dir.path(), None, t).unwrap();
    keep(dir.path(), Some(UUID), t).unwrap();
    keep(dir.path(), Some("not a token"), t).unwrap();
    assert!(!file(dir.path()).exists());
    assert_eq!(loaded(dir.path()), None);
}

#[test]
fn a_token_file_others_may_read_is_not_used_and_is_tightened_when_replaced() {
    let dir = folder("token-open");
    fs::write(file(dir.path()), UUID).unwrap();
    fs::set_permissions(file(dir.path()), fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(loaded(dir.path()), None);
    keep(dir.path(), Some(NEXT), &table().token).unwrap();
    let mode = fs::metadata(file(dir.path())).unwrap().permissions().mode();
    assert_eq!(mode & 0o077, 0);
}

#[test]
fn a_link_in_the_tokens_place_is_never_followed() {
    let dir = folder("token-link");
    let target = dir.path().join("elsewhere");
    fs::write(&target, UUID).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    symlink(&target, file(dir.path())).unwrap();
    assert_eq!(loaded(dir.path()), None);
    assert!(keep(dir.path(), Some(NEXT), &table().token).is_err());
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        UUID,
        "the link's target is untouched"
    );
}

#[test]
fn a_data_folder_others_may_write_in_or_a_linked_one_is_refused() {
    let dir = folder("token-shared");
    keep(dir.path(), Some(UUID), &table().token).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(loaded(dir.path()), None);
    assert!(keep(dir.path(), Some(NEXT), &table().token).is_err());
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let linked = dir.path().join("linked");
    symlink(dir.path(), &linked).unwrap();
    assert_eq!(loaded(&linked), None);
}

#[test]
fn a_portal_step_past_its_bound_gives_nothing_and_one_in_time_its_answer() {
    assert_eq!(
        zbus::block_on(within(Duration::ZERO, pending::<u8>())),
        None
    );
    let soon = within(Duration::from_secs(60), ready(5));
    assert_eq!(zbus::block_on(soon), Some(5));
}

#[test]
fn the_dialogs_wait_ends_once_the_last_handle_goes() {
    let (end, stop) = UnixStream::pair().unwrap();
    assert_eq!(zbus::block_on(unless_closed(&stop, ready(3))), Some(3));
    drop(end);
    assert_eq!(zbus::block_on(unless_closed(&stop, pending::<u8>())), None);
}

#[test]
fn the_eis_thread_wakes_for_its_socket_and_ends_once_the_last_handle_goes() {
    let (socket, mut compositor) = UnixStream::pair().unwrap();
    let (end, stop) = UnixStream::pair().unwrap();
    compositor.write_all(b"x").unwrap();
    assert_eq!(woke(&socket, &stop), Woke::Socket);
    drop(end);
    assert_eq!(
        woke(&socket, &stop),
        Woke::Closed,
        "the end wins over bytes left"
    );
}
