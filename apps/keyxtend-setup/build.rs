//! Embeds the setup helper's Windows manifest, which asks for an administrator and never for uiAccess (ADR-0115), and
//! its icon and version facts. It links Microsoft's C runtime into the helper and delay-loads every library Windows
//! would look for beside it, so a library planted there never runs as an administrator.

use std::env;
use std::error::Error;
use std::path::Path;

use embed_manifest::manifest::ExecutionLevel;
use embed_manifest::{embed_manifest, new_manifest};

/// The icon and version facts, as the app's build writes its own; `apps/keyxtend/tests/build_res.rs` checks them.
#[path = "../keyxtend/build/facts.rs"]
mod facts;
#[path = "../keyxtend/build/res.rs"]
mod res;

/// Program name inside the manifest.
const NAME: &str = "KeyXtend.Setup";
/// The linker's switch that delay-loads a library, and the helper library it needs.
const DELAY: &str = "/DELAYLOAD:";
const HELPER: &str = "delayimp.lib";
/// The repository's folder, from this package's, and its manifest.
const ROOT: &str = "../..";
const MANIFEST: &str = "Cargo.toml";
/// The root manifest's keys down to the libraries the helper delay-loads.
const DELAYED: [&str; 6] = [
    "workspace",
    "metadata",
    "stage",
    "windows",
    "setup",
    "delayed",
];
/// The only toolchain whose linker takes those.
const MSVC: &str = "msvc";
/// The linker's switches that drop a library it would take by default, and add one.
const DROP: &str = "/NODEFAULTLIB:";
const TAKE: &str = "/DEFAULTLIB:";
/// Microsoft's C runtime as a library beside the program, dropped, and linked into it, taken; Windows' own part of it
/// (`ucrt`) stays a system library.
const CRT_DROPPED: [&str; 8] = [
    "msvcrt.lib",
    "msvcrtd.lib",
    "vcruntime.lib",
    "vcruntimed.lib",
    "libvcruntimed.lib",
    "libcmtd.lib",
    "libucrt.lib",
    "libucrtd.lib",
];
const CRT_TAKEN: [&str; 3] = ["libcmt.lib", "libvcruntime.lib", "ucrt.lib"];

#[allow(
    clippy::print_stdout,
    reason = "Cargo reads build-script directives from stdout."
)]
fn main() -> Result<(), Box<dyn Error>> {
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest = new_manifest(NAME)
            .requested_execution_level(ExecutionLevel::RequireAdministrator)
            .ui_access(false);
        embed_manifest(manifest)?;
    }
    if env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == MSVC) {
        for lib in delayed(Path::new(ROOT))? {
            println!("cargo::rustc-link-arg-bins={DELAY}{lib}");
        }
        println!("cargo::rustc-link-arg-bins={HELPER}");
        for lib in CRT_DROPPED {
            println!("cargo::rustc-link-arg-bins={DROP}{lib}");
        }
        for lib in CRT_TAKEN {
            println!("cargo::rustc-link-arg-bins={TAKE}{lib}");
        }
        let out = env::var("OUT_DIR")?;
        let (program, version) = (env::var("CARGO_PKG_NAME")?, env::var("CARGO_PKG_VERSION")?);
        facts::link(Path::new(ROOT), &program, &version, Path::new(&out))?;
    }
    println!("cargo::rerun-if-changed=build.rs");
    Ok(())
}

/// The libraries the root manifest has the helper delay-load; none fails the build.
fn delayed(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let manifest: toml::Value = toml::from_str(&std::fs::read_to_string(root.join(MANIFEST))?)?;
    let list = DELAYED.iter().try_fold(&manifest, |at, key| at.get(key));
    let list = list
        .and_then(toml::Value::as_array)
        .ok_or("the root manifest lists no delayed library")?;
    let names: Option<Vec<String>> = list.iter().map(|v| v.as_str().map(str::to_owned)).collect();
    names
        .filter(|n| !n.is_empty())
        .ok_or_else(|| "the delayed libraries are not a list of names".into())
}
