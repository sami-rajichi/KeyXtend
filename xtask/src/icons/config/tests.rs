use serde_json::{Value, json};

use super::*;

/// `cargo metadata` JSON with the icon settings `icons`.
fn metadata(icons: &Value) -> String {
    json!({ "workspace_root": "/ws", "metadata": { "icons": icons } }).to_string()
}

/// Good settings for one icon.
fn good() -> Value {
    json!({
        "assets": "assets",
        "tolerance": 2,
        "made": [{ "name": "app", "full": "app.full", "small": "app.small" }],
        "windows": { "out": "out/windows", "sizes": [16], "png_from": 256 },
        "macos": { "out": "out/macos", "points": [16] },
        "linux": { "out": "out/linux", "sizes": [16] }
    })
}

#[test]
fn good_settings_load_and_make_no_mac_file_unless_asked() {
    let (root, config) = load(&metadata(&good())).unwrap();
    assert_eq!(root, PathBuf::from("/ws"));
    assert!(!config.made[0].macos);
}

#[test]
fn bad_settings_are_refused_by_name() {
    let cases = [
        ("/assets", json!("../assets"), "assets"),
        ("/windows/out", json!("C:/out"), "windows.out"),
        ("/linux/out", json!(""), "linux.out"),
        ("/made", json!([]), "made"),
        ("/made/0/name", json!("a/b"), "made.name"),
        ("/windows/sizes", json!([]), "windows.sizes"),
        ("/macos/points", json!([16, 0]), "macos.points"),
        ("/linux/sizes", json!([70_000]), "70000"),
    ];
    for (at, value, named) in cases {
        let mut icons = good();
        *icons.pointer_mut(at).unwrap() = value;
        let err = load(&metadata(&icons)).unwrap_err().to_string();
        assert!(err.contains(named), "{at}: {err}");
    }
}
