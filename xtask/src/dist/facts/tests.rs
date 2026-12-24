//! Tests of the facts the installer is built with, from a workspace's JSON and the real tables.

use super::*;
use crate::dist::config::tests::shipped;

/// The repository's root, from xtask's own folder.
fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `cargo metadata` JSON with the app at `version` and the programs' table.
fn json(version: &str) -> String {
    let programs = r#"{"product": "KeyXtend", "maker": "Sami Rajichi", "problems": "tickets",
        "keyxtend": {"about": "KeyXtend", "icons": ["keyxtend", "keyxtend-settings"]}}"#;
    format!(
        r#"{{"packages": [{{"name": "keyxtend", "version": "{version}",
        "repository": "https://github.com/sami-rajichi/KeyXtend"}}],
        "metadata": {{"programs": {programs}}}}}"#
    )
}

#[test]
fn every_fact_comes_from_its_table() {
    let f = Facts::read(&json("0.9.11-test"), &root(), "keyxtend", &shipped()).unwrap();
    assert_eq!(
        (f.product.as_str(), f.maker.as_str()),
        ("KeyXtend", "Sami Rajichi")
    );
    assert_eq!(
        f.problems,
        "https://github.com/sami-rajichi/KeyXtend/tickets"
    );
    assert_eq!(f.version.text, "0.9.11-test");
    assert_eq!(f.website, "https://sami-rajichi.github.io/KeyXtend/");
    assert_eq!(f.newest, "newest.json");
    assert_eq!(f.mutex, r"Local\KeyXtend.Running");
    assert_eq!(f.settings_id, "KeyXtend.Settings");
    assert_eq!(f.settings_icon, 1);
    assert_eq!(f.entry.value, "KeyXtend");
    assert_eq!(f.entry.command, r#""{app}\keyxtend.exe" --sign-in"#);
    assert_eq!(
        f.entry.key,
        r"Software\Microsoft\Windows\CurrentVersion\Run"
    );
    assert!(f.marks.ends_with(r"StartupApproved\Run"), "{}", f.marks);
    assert_eq!(
        (f.sign.switch.sign.as_str(), f.sign.codes.in_use),
        ("--sign", 6)
    );
    assert!(f.media.iter().any(|d| d == "mfplat.dll"));
    let langs: Vec<&str> = f.settings_names.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(langs, ["en", "fr", "ar"]);
}

#[test]
fn the_unreleased_version_is_refused() {
    let got = Facts::read(&json("0.0.0"), &root(), "keyxtend", &shipped());
    assert!(matches!(got, Err(DistError::Version(_))), "{got:?}");
}

#[test]
fn a_missing_package_or_settings_icon_is_named() {
    let got = Facts::read(&json("1.0.0"), &root(), "other", &shipped());
    assert!(matches!(got, Err(DistError::Text(_))), "{got:?}");
    let mut config = shipped();
    config.windows.settings_icon = "keyxtend-gear".into();
    let got = Facts::read(&json("1.0.0"), &root(), "keyxtend", &config);
    assert!(matches!(got, Err(DistError::Text(_))), "{got:?}");
}

/// The facts of a test release, from the real tables.
pub(crate) fn sample() -> Facts {
    Facts::read(&json("0.9.11-test"), &root(), "keyxtend", &shipped()).unwrap()
}
