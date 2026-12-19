//! What the system lists of a device, read from a folder laid out as the system's own.

use super::super::sys::may_point;
use super::table;
use std::fs;
use std::path::{Path, PathBuf};

/// A folder laid out as the system's device list, gone when dropped.
struct Root(PathBuf);

impl Root {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("kx-sys-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Self(dir)
    }

    /// Lists device `node` named `name` with its `key`, `rel` and `abs` words.
    fn add(&self, node: &str, name: &str, lists: [&str; 3]) {
        let s = &table().devices.sys;
        let dir = self.0.join(node);
        let caps = dir.join(&s.caps);
        fs::create_dir_all(&caps).unwrap();
        fs::write(dir.join(&s.name), format!("{name}\n")).unwrap();
        for (kind, words) in s.kinds.iter().zip(lists) {
            fs::write(caps.join(kind), format!("{words}\n")).unwrap();
        }
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const MOUSE: [&str; 3] = ["1f0000 0 0 0 0", "1943", "0"];
const PAD: [&str; 3] = ["6420 30000 0 0 0 0", "0", "660800011000003"];

#[test]
fn only_a_listed_mouse_may_point_and_our_own_copy_never() {
    let (t, root) = (table(), Root::new("list"));
    root.add("event3", "Logitech Mouse", MOUSE);
    root.add("event4", "Synaptics TouchPad", PAD);
    root.add(
        "event5",
        &format!("Logitech Mouse{}", t.devices.mark),
        MOUSE,
    );
    let may = |node: &str| may_point(t, &root.0, &Path::new("/dev/input").join(node));
    assert!(may("event3"));
    assert!(!may("event4"), "a touchpad stays the desktop's");
    assert!(!may("event5"), "our own copy");
}

#[test]
fn a_device_the_system_does_not_list_is_opened_to_find_out() {
    let (t, root) = (table(), Root::new("unlisted"));
    root.add("event6", "Odd", ["1z", "0", "0"]);
    assert!(may_point(t, &root.0, Path::new("/dev/input/event9")));
    assert!(may_point(t, &root.0, Path::new("/dev/input/event6")));
}
