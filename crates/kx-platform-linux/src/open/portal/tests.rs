use super::*;
use crate::testbus::{Fake, member, reply, serve};
use kx_test_support::tempdir::TempDir;
use rustix::fs::fcntl_getfl;
use std::fs::File;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use zbus::fdo;
use zbus::{Message, OwnedObjectPath};

/// What the stand-in portal saw of each call: its member, its text and its descriptor's inode.
type Seen = Arc<Mutex<Vec<(String, String, u64)>>>;

/// The options every ask carries.
type Options<'a> = HashMap<String, Variant<'a>>;

fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

/// A scratch folder holding `folder`, a link to it, `folder/inner`, and a file.
fn scratch(label: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let dir = TempDir::new(label).unwrap();
    let folder = dir.path().join("folder");
    std::fs::create_dir_all(folder.join("inner")).unwrap();
    let link = dir.path().join("link");
    symlink(&folder, &link).unwrap();
    let file = dir.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    (dir, folder, link, file)
}

/// The inode `held` names.
fn ino(held: &OwnedFd) -> u64 {
    File::from(held.try_clone().unwrap())
        .metadata()
        .unwrap()
        .ino()
}

#[test]
fn the_disk_tells_a_folder_a_link_and_a_file_and_takes_only_whole_paths() {
    let (dir, folder, link, file) = scratch("open-disk");
    let disk = LinuxDisk(table());
    assert_eq!(disk.found(&folder), Found::Folder);
    assert_eq!(disk.found(&link), Found::Linked);
    assert_eq!(disk.found(&file), Found::Other);
    assert_eq!(disk.found(&dir.path().join("gone")), Found::Other);
    assert!(disk.local(&folder));
    assert!(!disk.local(Path::new("folder")));
}

#[test]
fn a_folder_is_held_through_no_link_anywhere_on_its_path() {
    let (_dir, folder, link, file) = scratch("open-hold");
    let disk = LinuxDisk(table());
    let want = std::fs::metadata(&folder).unwrap().ino();
    assert_eq!(disk.hold(&folder).map(|h| ino(&h)), Ok(want));
    assert_eq!(disk.hold(&link).err(), Some(Found::Linked));
    assert_eq!(disk.hold(&link.join("inner")).err(), Some(Found::Linked));
    assert_eq!(disk.hold(&file).err(), Some(Found::Other));
}

#[test]
fn a_held_folder_is_a_path_descriptor_the_portal_takes() {
    let (_dir, folder, link, _file) = scratch("open-flags");
    for held in [
        LinuxDisk(table()).hold(&folder).unwrap(),
        reveal_hold(&link).unwrap(),
    ] {
        let flags = fcntl_getfl(&held).unwrap();
        assert!(flags.contains(OFlags::PATH), "{flags:?}");
        assert!(!flags.contains(OFlags::NOFOLLOW), "{flags:?}");
    }
}

#[test]
fn the_reveal_holds_a_whole_folder_through_links_and_nothing_else() {
    let (_dir, folder, link, file) = scratch("open-reveal");
    let want = std::fs::metadata(&folder).unwrap().ino();
    assert_eq!(reveal_hold(&link).map(|h| ino(&h)), Ok(want));
    assert_eq!(reveal_hold(&file).err(), Some(RevealError::Missing));
    let relative = Path::new("folder");
    assert_eq!(reveal_hold(relative).err(), Some(RevealError::Missing));
}

#[test]
fn the_bus_s_errors_read_as_no_portal_refused_or_lost() {
    let t = table();
    let fdo = |e: fdo::Error| zbus::Error::FDO(Box::new(e));
    assert_eq!(
        sent(t, &fdo(fdo::Error::ServiceUnknown(String::new()))),
        Sent::NoPortal
    );
    assert_eq!(
        sent(t, &fdo(fdo::Error::UnknownMethod(String::new()))),
        Sent::NoPortal
    );
    assert_eq!(
        sent(t, &fdo(fdo::Error::AccessDenied(String::new()))),
        Sent::Refused
    );
    let io = std::io::Error::from(std::io::ErrorKind::TimedOut);
    assert_eq!(sent(t, &zbus::Error::InputOutput(Arc::new(io))), Sent::Lost);
}

/// What the stand-in portal makes of a call: its text, or its descriptor's inode; `None` for a path descriptor opened
/// `O_NOFOLLOW`, which the real portal refuses (`xdp_app_info_get_path_for_fd`).
fn read(call: &Message) -> Option<(String, u64)> {
    let body = call.body();
    if let Ok((_, uri, _)) = body.deserialize::<(String, String, Options)>() {
        return Some((uri, 0));
    }
    let (_, fd, _): (String, Fd, Options) = body.deserialize().ok()?;
    let flags = fcntl_getfl(fd.as_fd()).ok()?;
    if flags.contains(OFlags::PATH | OFlags::NOFOLLOW) {
        return None;
    }
    let held = File::from(fd.as_fd().try_clone_to_owned().ok()?);
    Some((String::new(), held.metadata().ok()?.ino()))
}

/// A portal on the test's bus that records each call's member, its text and its descriptor's inode, and answers a
/// request's path, or refuses as the real one does.
fn portal(t: &'static Table) -> (Fake, Seen) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    let conn = serve(&t.portal.bus, move |conn, call: &Message| {
        let Some((text, ino)) = read(call) else {
            let no = fdo::Error::InvalidArgs(String::new());
            zbus::block_on(conn.reply_dbus_error(&call.header(), no)).unwrap();
            return;
        };
        kept.lock().unwrap().push((member(call), text, ino));
        let request =
            OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/request/1").unwrap();
        reply(conn, call, &request);
    });
    (conn, seen)
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn links_and_folders_reach_the_portal_as_text_and_a_held_folder() {
    let t = table();
    let (_portal, seen) = portal(t);
    let link = Link::new("https://translate.example/?q=a".to_owned()).unwrap();
    assert_eq!(LinuxWebLink::default().open(&link), Ok(()));
    let dir = TempDir::new("open-live").unwrap();
    let ino = std::fs::metadata(dir.path()).unwrap().ino();
    let folder = FolderPath::new(dir.path().to_owned()).unwrap();
    assert_eq!(LinuxFolderReveal::default().show(&folder), Ok(()));
    assert_eq!(LinuxReveal::default().show(dir.path()), Ok(()));
    let seen = seen.lock().unwrap();
    assert_eq!(seen[0], (t.portal.uri.clone(), link.expose().to_owned(), 0));
    assert_eq!(seen[1], (t.portal.file.clone(), String::new(), ino));
    assert_eq!(seen[2], (t.portal.file.clone(), String::new(), ino));
}

#[test]
#[ignore = "needs a session bus of its own: run under dbus-run-session"]
fn a_portal_that_says_no_refuses_and_a_link_through_a_folder_never_reaches_it() {
    let t = table();
    let asked = Arc::new(Mutex::new(0));
    let count = Arc::clone(&asked);
    let _portal = serve(&t.portal.bus, move |conn, call| {
        *count.lock().unwrap() += 1;
        let no = fdo::Error::AccessDenied(String::new());
        zbus::block_on(conn.reply_dbus_error(&call.header(), no)).unwrap();
    });
    let link = Link::new("https://translate.example/".to_owned()).unwrap();
    let refused = Err(LinkError::Refused(t.codes.refused));
    assert_eq!(LinuxWebLink::default().open(&link), refused);
    let (_dir, _folder, via, _file) = scratch("open-linked");
    let through = FolderPath::new(via.join("inner")).unwrap();
    assert_eq!(
        LinuxFolderReveal::default().show(&through),
        Err(FolderError::Linked)
    );
    assert_eq!(
        *asked.lock().unwrap(),
        1,
        "only the link reached the portal"
    );
}
