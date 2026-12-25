//! The folder for a PC without apt or without an administrator: the whole stage, the agreements among its notices, and
//! the script's own copy, which removes it all again without the network.

use std::path::{Path, PathBuf};
use std::process::Command;

use kx_platform::LICENCES_DIR;

use super::Parts;
use crate::dist::DistError;
use crate::dist::app::Own;
use crate::dist::tree::{Commit, Item, Tree, What, run};
use crate::dist::{job, portable};

/// The packer on every Linux, and what makes its file depend on nothing but the tree: the oldest form, which every `tar`
/// opens, the files in order, and no account of the PC that built it.
const PACKER: &str = "tar";
const SWITCHES: [&str; 5] = [
    "--format=ustar",
    "--sort=name",
    "--owner=0",
    "--group=0",
    "--numeric-owner",
];
/// The variables by which a PC changes what `tar` and `xz` do.
const VARS: [&str; 3] = ["TAR_OPTIONS", "XZ_OPT", "XZ_DEFAULTS"];

/// Everything of the folder, under the app's name: the stage's `files` in `stage`, and the script `kept`.
pub(super) fn items(
    p: &Parts,
    stage: &Path,
    files: &[PathBuf],
    kept: String,
) -> Result<Vec<Item>, String> {
    let app = p.stage.app.as_str();
    let programs = job::programs(p.stage, p.os());
    let staged = files.iter().map(|file| Item {
        at: portable::name(&[app], file),
        what: What::File {
            from: stage.join(file),
            runs: programs.contains(file),
        },
    });
    let notices = portable::name(&[app], &p.os().bin().join(LICENCES_DIR));
    let agreements = job::agreements(p.root, p.config)?;
    let agreements = agreements.into_iter().map(|(name, text)| Item {
        at: format!("{notices}/{name}"),
        what: What::Text(text),
    });
    let kept = Item {
        at: format!("{app}/{}", Own::read()?.kept),
        what: What::Text(kept),
    };
    Ok(staged.chain(agreements).chain([kept]).collect())
}

/// Packs the `items` as the file `archive`, each timed by `commit`.
pub(super) fn pack(
    items: &[Item],
    p: &Parts,
    archive: &Path,
    commit: &Commit,
) -> Result<(), DistError> {
    let tree = Tree::of(items.iter())?;
    let mut packer = Command::new(PACKER);
    packer
        .args(SWITCHES)
        .arg(format!("--mtime=@{}", commit.time))
        .arg(format!("--use-compress-program={}", p.install().press))
        .arg("--create")
        .arg("--file")
        .arg(archive)
        .arg("--directory")
        .arg(tree.path())
        .arg(&p.stage.app);
    for var in VARS {
        packer.env_remove(var);
    }
    run(&mut packer).map(drop)
}
