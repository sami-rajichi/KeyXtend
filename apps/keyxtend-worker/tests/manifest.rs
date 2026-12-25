//! The built worker carries a manifest that runs it as the user who starts it, never with uiAccess (ADR-0004), and its
//! icon and version facts, which Task Manager shows.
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

/// How the manifest runs a program as its caller, with no elevation.
const AS_INVOKER: &[u8] = br#"level="asInvoker""#;
/// How the manifest asks for uiAccess, and how it does not.
const ASKS: &[u8] = br#"uiAccess="true""#;
const REFUSES: &[u8] = br#"uiAccess="false""#;

/// True when `text` is somewhere in `bytes`.
fn holds(bytes: &[u8], text: &[u8]) -> bool {
    bytes.windows(text.len()).any(|w| w == text)
}

#[test]
fn the_worker_runs_as_its_caller_without_ui_access() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_keyxtend-worker")).unwrap();
    assert!(holds(&exe, AS_INVOKER), "no asInvoker manifest");
    assert!(holds(&exe, REFUSES) && !holds(&exe, ASKS));
}

/// The type of a manifest, and the id and language (US English) the linker gives the one it embeds.
const MANIFEST: usize = 24;
const MANIFEST_ID: usize = 1;
const MANIFEST_LANG: usize = 0x409;

#[test]
fn the_worker_holds_one_manifest_beside_its_icon_and_version_facts() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_keyxtend-worker")).unwrap();
    let held = pe::resources(&exe).unwrap();
    let manifests = held
        .iter()
        .filter(|r| r.kind == MANIFEST)
        .map(|r| (r.id, r.lang));
    assert_eq!(
        manifests.collect::<Vec<_>>(),
        [(MANIFEST_ID, MANIFEST_LANG)]
    );
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let (program, version) = (env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for e in facts::made(root, program, version).unwrap().entries {
        let same = |r: &&pe::Resource| (r.kind, r.id) == (e.kind.into(), e.id.into());
        let found = held.iter().find(same).unwrap();
        assert_eq!(found.data, e.data, "type {}, id {}", e.kind, e.id);
    }
}
