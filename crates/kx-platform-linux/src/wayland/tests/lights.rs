//! Caps Lock by the keyboards' lights, over folders laid out as the kernel's.

use super::table;
use crate::wayland::Lights;
use kx_test_support::tempdir::TempDir;
use std::fs;
use std::path::Path;

/// The shipped names over the lights in `root`.
fn lights(root: &Path) -> Lights {
    let shipped = &table().lights;
    Lights {
        root: root.into(),
        caps: shipped.caps.clone(),
        file: shipped.file.clone(),
        off: shipped.off.clone(),
    }
}

/// Light `name` in `root` at `level`, written as the kernel does.
fn light(root: &Path, name: &str, level: u8) {
    let dir = root.join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(&table().lights.file), format!("{level}\n")).unwrap();
}

#[test]
fn caps_lock_is_on_while_any_keyboards_light_is() {
    let dir = TempDir::new("lights").unwrap();
    let root = dir.path();
    light(root, "input2-numlock", 1);
    assert_eq!(lights(root).caps(), None, "no Caps Lock light");
    light(root, "input2-capslock", 0);
    assert_eq!(lights(root).caps(), Some(false), "Num Lock's is not asked");
    light(root, "input7-capslock", 1);
    assert_eq!(lights(root).caps(), Some(true));
    assert_eq!(lights(&root.join("none")).caps(), None);
}
