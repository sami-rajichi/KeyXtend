//! Tests of the package made from the shipped tables, the sample facts and a small stage, so every system proves what
//! the Linux build writes.

use super::*;
use crate::devtools::paths;
use crate::devtools::stage::{self, Host};
use crate::dist::config::tests::shipped;
use crate::dist::facts::tests::sample;
use crate::dist::tree;
use crate::test_support::TempDir;

mod files;
mod scripts;
mod words;

/// The repository's root, from xtask's own folder.
pub(in crate::dist) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The shipped stage settings, run with Linux's table.
pub(in crate::dist) fn stage_config() -> StageConfig {
    let text = include_str!("../../../../Cargo.toml");
    let manifest: toml::Value = toml::from_str(text).unwrap();
    let json = serde_json::json!({
        "packages": [],
        "workspace_root": root(),
        "target_directory": "target",
        "metadata": manifest["workspace"]["metadata"],
    });
    let config = stage::load(&json.to_string()).unwrap();
    StageConfig {
        host: Some(Host::Linux),
        ..config
    }
}

/// A small stage: the programs, a library, a notice, and what desktops read.
pub(in crate::dist) const STAGED: [&str; 8] = [
    "bin/keyxtend",
    "bin/keyxtend-worker",
    "bin/libggml.so.1",
    "bin/licenses/README.txt",
    "lib/libQt6Core.so.6",
    "share/applications/keyxtend.desktop",
    "share/applications/keyxtend-settings.desktop",
    "share/icons/hicolor/16x16/apps/keyxtend.png",
];

/// The package made of that stage, each of whose files holds 1500 bytes.
fn made() -> Package {
    let dir = TempDir::new("deb");
    for file in STAGED {
        let path = paths::join_rel(dir.path().to_path_buf(), file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, [0; 1500]).unwrap();
    }
    let files: Vec<PathBuf> = STAGED.iter().map(PathBuf::from).collect();
    let (stage, config, facts) = (stage_config(), shipped(), sample());
    let parts = Parts {
        root: &root(),
        stage: &stage,
        config: &config,
        facts: &facts,
        licence: &Licence {
            text: std::fs::read_to_string(root().join("LICENSE")).unwrap(),
            copyright: "Copyright (c) 2026 sami-rajichi".into(),
        },
        folder: dir.path(),
        files: &files,
        date: "2026-12-22",
    };
    package(&parts).unwrap()
}

/// The item of the package at `at`.
fn item<'a>(package: &'a Package, at: &str) -> &'a What {
    let found = package.items.iter().find(|i| i.at == at);
    &found.unwrap_or_else(|| panic!("nothing at {at}")).what
}

/// The text the package holds at `at`.
fn text<'a>(package: &'a Package, at: &str) -> &'a str {
    match item(package, at) {
        What::Text(text) => text,
        other => panic!("{at} is no made text: {other:?}"),
    }
}

/// The control file named `name`.
fn control<'a>(package: &'a Package, name: &str) -> &'a str {
    let at = format!("{CONTROL}/{name}");
    let found = package.control.iter().find(|i| i.at == at);
    match &found.unwrap_or_else(|| panic!("no {name}")).what {
        What::Text(text) | What::Script(text) => text,
        other => panic!("{name} is no made text: {other:?}"),
    }
}
