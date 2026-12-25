//! A library planted beside the helper never loads: among files named as its imports and the C runtime, a copy starts
//! and stops before any change. The same plant stops, at Windows' loader, a program that takes the runtime from there.
#![cfg(windows)]
#![allow(clippy::unwrap_used, reason = "a failed setup should fail the test")]

mod common;

use kx_platform_windows::sign::table::TABLE;
use kx_test_support::pe;
use kx_test_support::tempdir::TempDir;
use std::path::Path;
use std::process::{Command, ExitStatus};

/// What each planted file holds: no library Windows can load.
const PLANT: &[u8] = b"not a library";
/// The setting that has Windows start a program as its caller, though its manifest asks for an administrator.
const COMPAT: (&str, &str) = ("__COMPAT_LAYER", "RunAsInvoker");
/// A test name no test binary holds, so a copy of this one that starts runs nothing.
const NO_TEST: [&str; 2] = ["--exact", "no such test"];
/// The code Windows' loader ends a program with when a library it found has no image header, as a plant has
/// (`STATUS_INVALID_IMAGE_NOT_MZ`).
const NOT_AN_IMAGE: u32 = 0xC000_012F;

/// Copies `program` into `dir` among the planted libraries, and starts it there with `args`.
fn run_planted(program: &Path, dir: &Path, args: &[&str]) -> ExitStatus {
    let copy = dir.join(program.file_name().unwrap());
    std::fs::copy(program, &copy).unwrap();
    let pe::Imports { now, later } = pe::imports(&std::fs::read(&copy).unwrap()).unwrap();
    let runtime = common::names(&common::stage()["windows"]["runtime"], "libs");
    for lib in now.iter().chain(&later).chain(&runtime) {
        std::fs::write(dir.join(lib), PLANT).unwrap();
    }
    let mut run = Command::new(&copy);
    run.args(args).env(COMPAT.0, COMPAT.1).current_dir(dir);
    run.status().unwrap()
}

#[test]
fn a_library_planted_beside_the_helper_never_loads() {
    let t = TABLE.clone().unwrap();
    let stops = [t.codes.admin, t.codes.folder].map(i32::from);
    for switch in [&t.switch.sign, &t.switch.remove] {
        let dir = TempDir::new("setup-planted").unwrap();
        let helper = Path::new(env!("CARGO_BIN_EXE_keyxtend-setup"));
        let code = run_planted(helper, dir.path(), &[switch]).code();
        assert!(
            code.is_some_and(|c| stops.contains(&c)),
            "{switch}: {code:?}"
        );
    }
}

#[test]
fn the_same_plant_stops_a_program_that_takes_the_runtime_from_its_folder() {
    let dir = TempDir::new("setup-plant-check").unwrap();
    let this = std::env::current_exe().unwrap();
    let code = run_planted(&this, dir.path(), &NO_TEST).code();
    assert_eq!(code.map(i32::cast_unsigned), Some(NOT_AN_IMAGE));
}
