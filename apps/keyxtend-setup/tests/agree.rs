//! The helper's table agrees with the root manifest: it signs the program the stage ships, and the stage builds and
//! checks this package.
#![allow(clippy::unwrap_used, reason = "a failed read should fail the test")]

mod common;

use kx_platform_windows::sign::table::TABLE;
use std::path::Path;

/// A Windows program's file type.
const EXE: &str = "exe";

#[test]
fn the_helper_signs_the_program_the_stage_ships() {
    let t = TABLE.clone().unwrap();
    let app = common::stage()["app"].as_str().unwrap().to_owned();
    assert_eq!(
        Path::new(&t.files.program),
        Path::new(&app).with_extension(EXE)
    );
}

#[test]
fn the_stage_builds_this_package() {
    let setup = &common::stage()["windows"]["setup"];
    assert_eq!(setup["package"].as_str(), Some(env!("CARGO_PKG_NAME")));
}
