//! The uiAccess switch on real programs, with Windows as the judge: copies of this test's own file, given a manifest,
//! icons and a version by Windows' own resource writer. Windows reads each manifest back, and starts a copy that asks
//! for nothing. No copy that asks is started: what Windows does then depends on the PC's UAC, which CI has off.
#![cfg(windows)]
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    reason = "writes a copy's resources and reads its manifest; a failed setup should fail the test"
)]

use kx_platform_windows::uiaccess::switch::{self, OURS, Refusal};
use kx_test_support::tempdir::TempDir;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use windows::Win32::System::ApplicationInstallationAndServicing::{
    ACTCTX_RUN_LEVEL_AS_INVOKER, ACTCTXW, ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION, CreateActCtxW,
    QueryActCtxW, ReleaseActCtx,
};
use windows::Win32::System::LibraryLoader::{
    BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW,
};
use windows::Win32::System::SystemServices::RunlevelInformationInActivationContext;
use windows::Win32::System::WindowsProgramming::ACTCTX_FLAG_RESOURCE_NAME_VALID;
use windows::core::{HSTRING, PCWSTR};

#[path = "uiaccess/decoy.rs"]
mod decoy;

/// How our manifest asks for nothing, and for uiAccess.
const OFF: &str = r#"uiAccess="false""#;
const ON: &str = r#"uiAccess="true" "#;
/// American English.
const LANGUAGE: u16 = 1033;
/// An argument that has this test's file list its tests and end.
const LIST: &str = "--list";

/// A resource's number where Windows takes a name.
fn number(id: u16) -> PCWSTR {
    PCWSTR(std::ptr::without_provenance(usize::from(id)))
}

/// Writes `manifest`, icons that hold its bytes too and a version block into the program at `path`, in place of its own.
fn write_resources(path: &Path, manifest: &[u8]) {
    let resources = [
        (3, 1, manifest),
        (3, 2, manifest),
        (14, 1, manifest),
        (16, 1, b"a version block"),
        (24, 1, manifest),
    ];
    // SAFETY: the handle is used and ended here, and each buffer outlives its call.
    unsafe {
        let update = BeginUpdateResourceW(&HSTRING::from(path), true).unwrap();
        for (kind, id, data) in resources {
            let (at, len) = (
                data.as_ptr().cast::<c_void>(),
                u32::try_from(data.len()).unwrap(),
            );
            UpdateResourceW(update, number(kind), number(id), LANGUAGE, Some(at), len).unwrap();
        }
        EndUpdateResourceW(update, false).unwrap();
    }
}

/// A copy of this test's file named `name` in `dir`, whose manifest is `manifest`.
fn program(dir: &TempDir, name: &str, manifest: &[u8]) -> PathBuf {
    let copy = dir.path().join(name).with_extension("exe");
    std::fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
    write_resources(&copy, manifest);
    copy
}

/// The level and uiAccess Windows reads from the manifest of the program at `path`; none when it refuses the manifest.
fn read_by_windows(path: &Path) -> Option<ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION> {
    let name = HSTRING::from(path);
    let ask = ACTCTXW {
        cbSize: u32::try_from(size_of::<ACTCTXW>()).unwrap(),
        dwFlags: ACTCTX_FLAG_RESOURCE_NAME_VALID,
        lpSource: PCWSTR(name.as_ptr()),
        lpResourceName: number(1),
        ..ACTCTXW::default()
    };
    let mut read = ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION::default();
    // SAFETY: `ask` and `name` outlive the call; `read` is a buffer of the size given; the context is released once.
    unsafe {
        let context = CreateActCtxW(&raw const ask).ok()?;
        let (to, len) = ((&raw mut read).cast::<c_void>(), size_of_val(&read));
        let class = RunlevelInformationInActivationContext.0.cast_unsigned();
        let done = QueryActCtxW(0, context, None, class, Some(to), len, None);
        ReleaseActCtx(context);
        done.unwrap();
    }
    Some(read)
}

/// Whether Windows starts the unsigned program at `path`, which then only lists its tests.
fn starts(path: &Path) -> bool {
    let mut run = Command::new(path);
    let end = run.arg(LIST).stdout(Stdio::null()).status();
    end.unwrap().success()
}

/// What the switch makes of the program at `path`: its answer, and why it refuses it.
fn judged(path: &Path) -> (Result<bool, Refusal>, Option<Refusal>) {
    let mut bytes = std::fs::read(path).unwrap();
    (switch::asks(&bytes), switch::turn_on(&mut bytes).err())
}

#[test]
fn windows_reads_uiaccess_on_in_a_real_program_after_the_switch() {
    let dir = TempDir::new("uiaccess").unwrap();
    let off = program(&dir, "off", OURS.as_bytes());
    assert_eq!(read_by_windows(&off).unwrap().UiAccess, 0);
    assert!(starts(&off));

    let before = std::fs::read(&off).unwrap();
    let mut after = before.clone();
    switch::turn_on(&mut after).unwrap();
    let changed: Vec<usize> = (0..before.len())
        .filter(|i| before[*i] != after[*i])
        .collect();
    let span = changed.last().unwrap() - changed[0];
    assert!(span < OFF.len(), "one ask changed");
    // A file of another name, as Windows remembers a manifest by its file.
    let on = dir.path().join("on.exe");
    std::fs::write(&on, after).unwrap();
    let read = read_by_windows(&on).unwrap();
    assert_eq!(
        (read.UiAccess, read.RunLevel),
        (1, ACTCTX_RUN_LEVEL_AS_INVOKER)
    );
}

#[test]
fn a_manifest_windows_reads_another_way_than_its_text_looks_is_refused() {
    let dir = TempDir::new("uiaccess-forms").unwrap();
    for (name, manifest, windows) in decoy::forms() {
        let path = program(&dir, name, &manifest);
        let read = read_by_windows(&path).map(|r| r.UiAccess);
        assert_eq!(read, windows, "{name}, as Windows reads it");
        let refused = (Err(Refusal::Foreign), Some(Refusal::Foreign));
        assert_eq!(judged(&path), refused, "{name}");
    }
}

#[test]
fn a_program_with_a_second_place_for_its_resources_is_refused() {
    let dir = TempDir::new("uiaccess-decoy").unwrap();
    let off = program(&dir, "off", OURS.as_bytes());
    let on = program(&dir, "on", OURS.replace(OFF, ON).as_bytes());
    for (name, own, other, asks) in [("hidden", &on, &off, 1), ("seen", &off, &on, 0)] {
        let path = dir.path().join(name).with_extension("exe");
        decoy::cover(own, other, &path);
        let read = read_by_windows(&path).map(|r| r.UiAccess);
        assert_eq!(read, Some(asks), "{name}, as Windows reads it");
        let refused = (Err(Refusal::Damaged), Some(Refusal::Damaged));
        assert_eq!(judged(&path), refused, "{name}");
    }
}

#[test]
fn a_program_whose_relocations_reach_its_manifest_is_refused() {
    let dir = TempDir::new("uiaccess-moved").unwrap();
    let own = program(&dir, "own", OURS.as_bytes());
    let path = dir.path().join("moved.exe");
    decoy::move_manifest(&own, &path);
    assert!(read_by_windows(&path).is_none(), "Windows changed the text");
    let refused = (Err(Refusal::Damaged), Some(Refusal::Damaged));
    assert_eq!(judged(&path), refused);
}
