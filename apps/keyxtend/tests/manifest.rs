//! The built app never asks for uiAccess, so it starts unsigned from any folder; only a build that pins where code
//! loads from takes the switch that turns it on in the finished file (ADR-0108). Every release build opens no console,
//! and pins but for the gate-only ones, which alone hold their flags. Each holds one manifest beside its icon and
//! version facts.
#![cfg(windows)]
#![allow(clippy::unwrap_used, reason = "a failed read should fail the test")]

#[allow(dead_code, reason = "Only the build scripts link.")]
#[path = "../build/facts.rs"]
mod facts;
#[allow(dead_code, reason = "Only the build scripts write the file.")]
#[path = "../build/res.rs"]
mod res;

use keyxtend::{NO_CONSOLE, PINNED};
use kx_platform_windows::uiaccess::switch::{self, Refusal};
use kx_test_support::pe;
use std::path::Path;
use std::process::{Command, Stdio};

/// The built app's file.
const EXE: &str = env!("CARGO_BIN_EXE_keyxtend");
/// How the manifest asks for uiAccess.
const ASKS: &[u8] = br#"uiAccess="true""#;
/// An argument the app refuses before it opens or shows anything.
const UNKNOWN: &str = "--no-such-argument";

/// How the manifest asks for UTF-8 narrow text, so the C runtime narrows no variable's name by best fit.
const UTF8: &[u8] = b">UTF-8</activeCodePage>";
/// Where the PE header's place is written, and the subsystem's place after that header.
const PE_AT: usize = 0x3C;
const SUBSYSTEM_AT: usize = 4 + 20 + 68;
/// The subsystem of a window app, which opens no console.
const WINDOWS_APP: u16 = 2;

/// The built app.
fn exe() -> Vec<u8> {
    std::fs::read(EXE).unwrap()
}

/// The subsystem in `exe`'s PE header.
fn subsystem(exe: &[u8]) -> u16 {
    let pe = u32::from_le_bytes(exe[PE_AT..PE_AT + 4].try_into().unwrap());
    let at = usize::try_from(pe).unwrap() + SUBSYSTEM_AT;
    u16::from_le_bytes([exe[at], exe[at + 1]])
}

/// True when `text` is somewhere in `bytes`.
fn holds(bytes: &[u8], text: &[u8]) -> bool {
    bytes.windows(text.len()).any(|w| w == text)
}

#[test]
fn every_build_holds_our_manifest_and_asks_for_no_ui_access() {
    assert_eq!(switch::asks(&exe()), Ok(false));
}

#[test]
fn only_a_build_that_pins_its_folders_takes_the_switch() {
    let (before, mut after) = (exe(), exe());
    assert_eq!(holds(&before, switch::PINS.as_bytes()), PINNED);
    if !PINNED {
        assert_eq!(switch::turn_on(&mut after), Err(Refusal::Unpinned));
        assert!(after == before, "a refused program stays as it was");
        return;
    }
    assert_eq!(switch::turn_on(&mut after), Ok(()));
    assert_eq!(switch::asks(&after), Ok(true));
    let mut changed = (0..before.len()).filter(|i| before[*i] != after[*i]);
    let first = changed.next().unwrap();
    let span = changed.next_back().unwrap() - first;
    assert!(span < ASKS.len(), "one attribute changed");
    assert!(holds(&after[first - ASKS.len()..], ASKS));
}

#[test]
fn every_release_build_pins_its_folders_but_the_gate_ones() {
    let gate = cfg!(any(feature = "gate-input", feature = "gate-voice"));
    assert_eq!(PINNED, NO_CONSOLE && !gate);
}

#[test]
fn the_unsigned_exe_starts_and_ends_at_an_argument_it_does_not_know() {
    let mut run = Command::new(EXE);
    run.arg(UNKNOWN).stdout(Stdio::null()).stderr(Stdio::null());
    let ended = run.status().expect("Windows starts it without a signature");
    assert_eq!(ended.code(), Some(1));
}

#[test]
fn the_no_console_build_opens_no_console() {
    assert_eq!(subsystem(&exe()) == WINDOWS_APP, NO_CONSOLE);
}

/// The type of a manifest, and the id and language (US English) the linker gives the one it embeds.
const MANIFEST: usize = 24;
const MANIFEST_ID: usize = 1;
const MANIFEST_LANG: usize = 0x409;

#[test]
fn the_exe_holds_one_manifest_beside_its_icon_and_version_facts() {
    let held = pe::resources(&exe()).unwrap();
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
    let made = facts::made(root, program, version).unwrap().entries;
    assert_eq!(held.len(), made.len() + 1, "nothing else");
    for e in &made {
        let same = |r: &&pe::Resource| (r.kind, r.id) == (e.kind.into(), e.id.into());
        let found = held.iter().find(same).unwrap();
        assert_eq!(found.data, e.data, "type {}, id {}", e.kind, e.id);
    }
}

/// A pin of Settings' taskbar button names its icon by the group's number in the exe.
#[test]
fn the_pinned_settings_button_names_settings_own_icon() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
    let root: toml::Value = toml::from_str(&std::fs::read_to_string(root).unwrap()).unwrap();
    let icons = &root["workspace"]["metadata"]["programs"]["keyxtend"]["icons"];
    let at = usize::from(kx_platform_windows::task::SETTINGS_ICON) - 1;
    assert_eq!(icons[at].as_str(), Some("keyxtend-settings"));
}

#[test]
fn the_exe_reads_narrow_text_as_utf8() {
    assert!(holds(&exe(), UTF8));
}

#[test]
fn only_the_gate_build_holds_the_gate_flag() {
    let held = holds(&exe(), keyxtend::args::SIM_INPUT.as_bytes());
    assert_eq!(held, cfg!(feature = "gate-input"));
}

#[test]
fn only_the_voice_gate_build_holds_the_sound_flag() {
    let held = holds(&exe(), kx_ipc::SOUND_FLAG.as_bytes());
    assert_eq!(held, cfg!(feature = "gate-voice"));
}
