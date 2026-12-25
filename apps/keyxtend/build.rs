//! Links in the Windows manifest, the adapter's own file (no uiAccess, which is turned on in the finished file
//! (ADR-0108), per-monitor DPI, UTF-8, no elevation), with the program's icon and version facts. It sets
//! `kx_no_console` in every release build, and `kx_pinned` in each without a gate-only feature. On MSVC it also stops
//! the linker writing an import library for Qt's exported QML registration, as `kx-ui`'s own link arguments stop here.
//! A Linux release program finds Qt's libraries by a RUNPATH from the stage's layout. Every build takes the maker's
//! name for the About page.

#[path = "build/choice.rs"]
mod choice;
#[path = "build/facts.rs"]
mod facts;
#[path = "build/res.rs"]
mod res;

use std::env;
use std::error::Error;
use std::path::Path;

/// The manifest, from this package's folder; the switch that turns uiAccess on takes no other. Its own version stays
/// `1.0.0.0` in every release, as nothing shows it.
const MANIFEST: &str = "../../crates/kx-platform-windows/src/uiaccess/keyxtend.manifest";
/// The cfg set in the build that pins the folders it loads from.
const PINNED_CFG: &str = "kx_pinned";
/// The cfg set in every build that opens no console window, a superset of the pinned one.
const NO_CONSOLE_CFG: &str = "kx_no_console";
/// MSVC switches that stop the linker writing an import library and its exports file.
const NO_IMPORT_LIB: &[&str] = &["/NOIMPLIB", "/NOEXP"];
/// The target environment that takes them.
const MSVC: &str = "msvc";
/// The repository's folder, from this package's, and the root manifest in it, which lays out the stage.
const ROOT: &str = "../..";
const ROOT_MANIFEST: &str = "../../Cargo.toml";
/// The variables the About page's code reads, each with the root manifest's fact it holds.
const ABOUT: [(&str, &str); 2] = [("KX_MAKER", "maker"), ("KX_PROBLEMS", "problems")];
/// The linker switch that sets a program's RUNPATH.
const RPATH_ARG: &str = "-Wl,-rpath,";

#[allow(
    clippy::print_stdout,
    reason = "Cargo reads build-script directives from stdout."
)]
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rustc-check-cfg=cfg({PINNED_CFG})");
    println!("cargo::rustc-check-cfg=cfg({NO_CONSOLE_CFG})");
    let profile = env::var("PROFILE").unwrap_or_default();
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let gate = choice::GATE_VARS.iter().any(|v| env::var_os(v).is_some());
        println!("cargo::rerun-if-changed={MANIFEST}");
        embed_manifest::embed_manifest_file(MANIFEST)?;
        if choice::pins(&profile, gate) {
            println!("cargo::rustc-cfg={PINNED_CFG}");
        }
        if choice::no_console(&profile) {
            println!("cargo::rustc-cfg={NO_CONSOLE_CFG}");
        }
    }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok(MSVC) {
        for arg in NO_IMPORT_LIB {
            println!("cargo::rustc-link-arg={arg}");
        }
        let out = env::var("OUT_DIR")?;
        let (program, version) = (env::var("CARGO_PKG_NAME")?, env::var("CARGO_PKG_VERSION")?);
        facts::link(Path::new(ROOT), &program, &version, Path::new(&out))?;
    }
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if choice::links_runpath(&profile, &os) {
        link_runpath()?;
    }
    println!("cargo::rerun-if-changed={ROOT_MANIFEST}");
    let manifest: toml::Value = toml::from_str(&std::fs::read_to_string(ROOT_MANIFEST)?)?;
    for (var, name) in ABOUT {
        println!("cargo::rustc-env={var}={}", facts::fact(&manifest, name)?);
    }
    // Cargo rebuilds and reruns this script when `build/choice.rs` changes too, as the script's own module.
    println!("cargo::rerun-if-changed=build.rs");
    Ok(())
}

/// Links the program with the RUNPATH the stage's Linux layout gives, so it finds Qt's libraries in the stage.
#[allow(
    clippy::print_stdout,
    reason = "Cargo reads build-script directives from stdout."
)]
fn link_runpath() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed={ROOT_MANIFEST}");
    let path = choice::runpath(&std::fs::read_to_string(ROOT_MANIFEST)?)?;
    println!("cargo::rustc-link-arg-bins={RPATH_ARG}{path}");
    Ok(())
}
