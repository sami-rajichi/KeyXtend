//! The built helper asks Windows for an administrator and never for uiAccess (ADR-0115), and holds one manifest beside
//! its icon and version facts, which Task Manager shows.
#![cfg(windows)]
#![allow(clippy::unwrap_used, reason = "a failed read should fail the test")]

#[allow(dead_code, reason = "Only the build scripts link.")]
#[path = "../../keyxtend/build/facts.rs"]
mod facts;
#[allow(dead_code, reason = "Only the build scripts write the file.")]
#[path = "../../keyxtend/build/res.rs"]
mod res;

use kx_test_support::pe;
use std::path::Path;

/// How the manifest asks for an administrator.
const ADMIN: &[u8] = br#"level="requireAdministrator""#;
/// How the manifest asks for uiAccess, and how it does not.
const ASKS: &[u8] = br#"uiAccess="true""#;
const REFUSES: &[u8] = br#"uiAccess="false""#;
/// The type of a manifest, and the id and language (US English) the linker gives the one it embeds.
const MANIFEST: usize = 24;
const MANIFEST_ID: usize = 1;
const MANIFEST_LANG: usize = 0x409;

/// The built helper's bytes.
fn exe() -> Vec<u8> {
    std::fs::read(env!("CARGO_BIN_EXE_keyxtend-setup")).unwrap()
}

/// The helper's one manifest; its code holds the switch's texts too, so only the manifest itself tells.
fn manifest() -> Vec<u8> {
    let held = pe::resources(&exe()).unwrap();
    held.into_iter().find(|r| r.kind == MANIFEST).unwrap().data
}

/// True when `text` is somewhere in `bytes`.
fn holds(bytes: &[u8], text: &[u8]) -> bool {
    bytes.windows(text.len()).any(|w| w == text)
}

#[test]
fn the_helper_asks_for_an_administrator_and_never_for_ui_access() {
    let manifest = manifest();
    assert!(holds(&manifest, ADMIN), "no requireAdministrator manifest");
    assert!(holds(&manifest, REFUSES) && !holds(&manifest, ASKS));
}

#[test]
fn the_helper_holds_one_manifest_beside_its_icon_and_version_facts() {
    let held = pe::resources(&exe()).unwrap();
    let manifests = held.iter().filter(|r| r.kind == MANIFEST);
    let manifests: Vec<_> = manifests.map(|r| (r.id, r.lang)).collect();
    assert_eq!(manifests, [(MANIFEST_ID, MANIFEST_LANG)]);
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let (program, version) = (env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for e in facts::made(root, program, version).unwrap().entries {
        let same = |r: &&pe::Resource| (r.kind, r.id) == (e.kind.into(), e.id.into());
        let found = held.iter().find(same).unwrap();
        assert_eq!(found.data, e.data, "type {}, id {}", e.kind, e.id);
    }
}
