//! Embeds the worker's Windows manifest, with no elevation and no uiAccess (ADR-0004), its icon and its version facts,
//! which Task Manager shows, and delay-loads the recorder's Media Foundation libraries, so a system without them starts
//! every other job (edge 14). On Linux it puts the speech engine's libraries beside the worker, which looks for them
//! there (ADR-0101).

use std::env;
use std::error::Error;
use std::path::Path;

use embed_manifest::manifest::ExecutionLevel;
use embed_manifest::{embed_manifest, new_manifest};

/// The engine's Linux copy, checked by `tests/build_engine.rs`.
#[path = "build/engine.rs"]
mod engine;

/// The icon and version facts, as the app's build writes its own; `apps/keyxtend/tests/build_res.rs` checks them.
#[path = "../keyxtend/build/facts.rs"]
mod facts;
#[path = "../keyxtend/build/res.rs"]
mod res;

/// The recorder's own table reader, so its checks and names hold here too; the build uses only its libraries. Its
/// crate formats it, so rustfmt skips it here.
#[allow(dead_code, reason = "The build reads only the table's libraries.")]
#[path = "../../crates/kx-platform-record/src/table.rs"]
#[rustfmt::skip]
mod table;

/// Program name inside the manifest.
const NAME: &str = "KeyXtend.Worker";
/// The linker's switch that delay-loads a library, and the helper library it needs.
const DELAY: &str = "/DELAYLOAD:";
const HELPER: &str = "delayimp.lib";
/// The repository's folder, from this package's.
const ROOT: &str = "../..";
/// The only toolchain whose linker takes those.
const MSVC: &str = "msvc";
/// The target system whose worker gets the engine's libraries beside it, and the variable its engine feature sets.
const LINUX: &str = "linux";
const ENGINE_VAR: &str = "CARGO_FEATURE_ENGINE";
/// The linker switch that sets a program's RUNPATH.
const RPATH_ARG: &str = "-Wl,-rpath,";

#[allow(
    clippy::print_stdout,
    reason = "Cargo reads build-script directives from stdout."
)]
fn main() -> Result<(), Box<dyn Error>> {
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest = new_manifest(NAME)
            .requested_execution_level(ExecutionLevel::AsInvoker)
            .ui_access(false);
        embed_manifest(manifest)?;
    }
    if env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == MSVC) {
        // A table with no libraries, or none at all, fails the build rather than delay-loading nothing.
        let shipped = table::Table::parse(table::TEXT)?;
        for dll in &shipped.media_dlls {
            println!("cargo::rustc-link-arg-bins={DELAY}{dll}");
        }
        println!("cargo::rustc-link-arg-bins={HELPER}");
        let out = env::var("OUT_DIR")?;
        let (program, version) = (env::var("CARGO_PKG_NAME")?, env::var("CARGO_PKG_VERSION")?);
        facts::link(Path::new(ROOT), &program, &version, Path::new(&out))?;
    }
    let linux = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == LINUX);
    if linux && env::var_os(ENGINE_VAR).is_some() {
        place_engine()?;
    }
    // The table's files are compiled into this script, so a change to them rebuilds and reruns it.
    println!("cargo::rerun-if-changed=build.rs");
    Ok(())
}

/// Copies the engine's libraries and processor variants beside the worker, failing on a folder that holds none, and
/// links the worker to look in its own folder.
#[allow(
    clippy::print_stdout,
    reason = "Cargo reads build-script directives from stdout."
)]
fn place_engine() -> Result<(), Box<dyn Error>> {
    let out = env::var_os("OUT_DIR").ok_or("cargo sets OUT_DIR")?;
    let profile = engine::profile(Path::new(&out)).ok_or("no profile folder above OUT_DIR")?;
    for var in engine::DIRS {
        println!("cargo::rerun-if-env-changed={var}");
        let from = env::var_os(var).ok_or_else(|| format!("{var} is not set"))?;
        if engine::copy(Path::new(&from), &profile)? == 0 {
            return Err(format!("{var} holds no library").into());
        }
    }
    println!(
        "cargo::rustc-link-arg-bins={RPATH_ARG}{}",
        engine::OWN_FOLDER
    );
    Ok(())
}
