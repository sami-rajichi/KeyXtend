//! The last step, on Linux: the package's tree with its control files, given to `dpkg-deb`.

use std::path::Path;
use std::process::Command;

use super::Package;
use crate::dist::DistError;
use crate::dist::tree::{Commit, Tree, run};

/// Debian's packer, on every Debian and Ubuntu, and its switches: the administrator owns every file, whoever builds it,
/// and `xz` packs it, which every system of the base opens.
const PACKER: &str = "dpkg-deb";
const SWITCHES: [&str; 3] = ["--root-owner-group", "-Zxz", "--build"];
/// The variable the packer takes the newest time from, so the same input gives the same bytes.
const TIME_VAR: &str = "SOURCE_DATE_EPOCH";

/// Builds `package` as the file `deb`, timed by `commit`.
pub(super) fn build(package: &Package, deb: &Path, commit: &Commit) -> Result<(), DistError> {
    let tree = Tree::of(package.items.iter().chain(&package.control))?;
    let mut packer = Command::new(PACKER);
    packer
        .args(SWITCHES)
        .arg(tree.path())
        .arg(deb)
        .env(TIME_VAR, commit.time.to_string());
    run(&mut packer).map(drop)
}
