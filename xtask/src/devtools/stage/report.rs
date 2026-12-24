//! What `cargo xtask stage` says when it is done.

use std::path::Path;

use super::StageConfig;
use super::check::{Size, Summary};
use crate::devtools::config::DevSetup;
use crate::devtools::{DevError, paths};

/// Prints where the `stage` is, its files, its download against the budget beside its installed size, the shares of
/// the packs, the engine and the voice files where they ship, and a runtime older than what it must run.
pub(crate) fn print(
    setup: &DevSetup,
    stage: &Path,
    config: &StageConfig,
    summary: &Summary,
) -> Result<(), DevError> {
    let os = config.os()?;
    let rel = stage.strip_prefix(&setup.root).unwrap_or(stage);
    println!("Staged {}: {} files.", paths::text(rel), summary.files);
    let (size, max) = (summary.size, config.max_mb);
    let (mb, installed) = (size.mb(), size.raw_mb());
    println!("Download: {mb} MB deflated of the {max} MB budget; {installed} MB installed.");
    if os.words {
        share("Word packs", summary.packs);
    }
    if os.worker.speaks() {
        share("Speech engine", summary.engine);
        share("Voice files", summary.voice);
    }
    let runtime = os.runtime.as_ref();
    if let Some(behind) = runtime.and_then(|r| r.behind(stage, &paths::files(stage).ok()?)) {
        println!("For tests only: {behind}. Update Visual Studio before a release.");
    }
    Ok(())
}

/// Prints one part's share of the stage.
fn share(what: &str, part: Size) {
    let (mb, installed) = (part.mb(), part.raw_mb());
    println!("{what}: {mb} MB deflated of it, {installed} MB installed.");
}
