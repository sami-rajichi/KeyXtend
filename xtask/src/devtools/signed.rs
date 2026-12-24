//! The signed copy of a build folder that `dev-install` installs (ADR-0108): uiAccess is turned on, signed and checked
//! in the copy alone, so the folder `cargo xtask stage` made stays as it was.

use std::path::{Path, PathBuf};

use super::check::verify_args;
use super::config::{DevSetup, DevToolsConfig};
use super::install::holds_app;
use super::stage::{self, Copy, StageError};
use super::{DevError, own, paths, ps, sdk, uiaccess};

/// `signtool` subcommand that signs files.
const SIGN: &str = "sign";
/// `signtool` flag naming the current-user store that holds the key.
const STORE_FLAG: &str = "/s";
/// `signtool` flag choosing the certificate by thumbprint.
const SHA1_FLAG: &str = "/sha1";
/// `signtool` flag that sets the file digest algorithm.
const DIGEST_FLAG: &str = "/fd";
/// File extension of the programs that get signed.
const EXE_EXT: &str = "exe";

/// `signtool` arguments that sign `exe` with the test certificate.
pub(crate) fn sign_args(config: &DevToolsConfig, thumbprint: &str, exe: &Path) -> Vec<String> {
    [SIGN, STORE_FLAG, &config.user_store, SHA1_FLAG, thumbprint]
        .into_iter()
        .chain([DIGEST_FLAG, &config.digest])
        .map(ToString::to_string)
        .chain([paths::text(exe)])
        .collect()
}

/// The `.exe` files directly inside `folder`, sorted; none means the wrong folder was given.
pub(crate) fn exes(folder: &Path) -> Result<Vec<PathBuf>, DevError> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_exe(path))
        .collect();
    if found.is_empty() {
        return Err(StageError::NoExe(paths::text(folder)).into());
    }
    found.sort();
    Ok(found)
}

/// True if `path` has the program extension, in any letter case.
fn is_exe(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(EXE_EXT))
}

/// Makes `copy` a copy of the build folder `source` whose app `program` asks for uiAccess, and has `seal` sign and check
/// each program in it. One an earlier stop left goes first, a refused one goes at once, and `source` is only read.
pub(crate) fn make(
    source: &Path,
    copy: &Path,
    program: &str,
    seal: impl Fn(&Path) -> Result<(), DevError>,
) -> Result<(), DevError> {
    if paths::overlaps(source, copy) {
        return Err(DevError::Overlap(paths::text(source)));
    }
    let made = fill(source, copy, program, seal);
    if made.is_err() {
        // The refusal says more than why its copy stayed; the next run deletes that one.
        let _ = own::clear(copy);
    }
    made
}

/// Empties `copy`, if it is one these tools made, fills it from `source`, turns the app's uiAccess on and seals each program.
fn fill(
    source: &Path,
    copy: &Path,
    program: &str,
    seal: impl Fn(&Path) -> Result<(), DevError>,
) -> Result<(), DevError> {
    let files = paths::files(source)?.into_iter().map(|to| Copy {
        from: source.join(&to),
        to,
    });
    let files: Vec<Copy> = files.collect();
    own::begin(copy, files.iter().map(|f| &f.to))?;
    stage::copy(copy, &files)?;
    if holds_app(copy, program) {
        uiaccess::turn_on(&copy.join(program))?;
    }
    exes(copy)?.iter().try_for_each(|exe| seal(exe))
}

/// The signed copy of `source` in the output folder, whose app `program` asks for uiAccess, under the certificate
/// `thumbprint`.
pub(crate) fn copy_of(
    setup: &DevSetup,
    source: &Path,
    program: &str,
    thumbprint: &str,
) -> Result<PathBuf, DevError> {
    let config = &setup.config;
    let tool = paths::text(&sdk::find_tool(config, &config.signtool)?);
    let copy = setup.out(&config.signed_dir);
    make(source, &copy, program, |exe| {
        for args in [sign_args(config, thumbprint, exe), verify_args(exe)] {
            ps::run(&config.signtool, &tool, &args)?;
        }
        Ok(())
    })?;
    Ok(copy)
}

#[cfg(test)]
mod tests;
