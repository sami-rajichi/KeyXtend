//! The control fields the package manager reads: what the package needs, its installed size and its long description.

use std::collections::BTreeSet;

use crate::devtools::stage::OsStage;
use crate::dist::config::Oldest;
use crate::dist::tree::{Item, What, folders};

/// Debian's words between a package's names, one of which is enough, and between two needs.
const OR: &str = " | ";
const AND: &str = ", ";
/// The bytes the installed size counts in.
const KIB: u64 = 1024;
/// The most bytes of a description's line, with the space before it, and what stands for an empty line.
const WIDTH: usize = 80;
const EMPTY: &str = " .";

/// The packages the stage needs, from the system table of `os`, each once and in order; those of `oldest`'s library in
/// the base's version or later.
pub(super) fn depends(os: &OsStage, oldest: &Oldest) -> Result<String, String> {
    let lib = &oldest.lib;
    let bound = os
        .system
        .get(lib)
        .ok_or(format!("{lib} is off the table"))?;
    let base = self::oldest(os, oldest)?;
    let one = |names: &Vec<String>| {
        let version = if names == bound {
            format!(" (>= {base})")
        } else {
            String::new()
        };
        let names: Vec<String> = names.iter().map(|n| format!("{n}{version}")).collect();
        names.join(OR)
    };
    let needs: BTreeSet<String> = os.system.values().map(one).collect();
    Ok(needs.into_iter().collect::<Vec<_>>().join(AND))
}

/// The version the base system of `os` has of the library `oldest` names.
pub(in crate::dist) fn oldest<'a>(os: &'a OsStage, oldest: &Oldest) -> Result<&'a str, String> {
    let base = os.base.as_ref().and_then(|b| b.newest.get(&oldest.family));
    base.map(String::as_str)
        .ok_or(format!("the base has no {}", oldest.family))
}

/// The KiB `items` take once installed, as Debian counts them: each file rounded up, and one for each folder and link.
pub(in crate::dist) fn size(items: &[Item]) -> std::io::Result<u64> {
    let mut sum = 0;
    for item in items {
        sum += match &item.what {
            What::File { from, .. } => std::fs::metadata(from)?.len().div_ceil(KIB),
            What::Text(text) | What::Script(text) => {
                u64::try_from(text.len()).unwrap_or(u64::MAX).div_ceil(KIB)
            }
            What::Link(_) => 1,
        };
    }
    let folders = folders(items.iter()).len();
    Ok(sum + u64::try_from(folders).unwrap_or(u64::MAX))
}

/// The description's `paragraphs` in short lines, each after a space, with a dot alone between two of them.
pub(super) fn long(paragraphs: &[String]) -> String {
    let wrapped = paragraphs.iter().map(|p| wrap(p));
    wrapped.collect::<Vec<_>>().join(&format!("\n{EMPTY}\n"))
}

/// `text` in lines of `WIDTH` bytes at most, each after a space; a longer word keeps a line of its own.
fn wrap(text: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= WIDTH => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(format!(" {word}")),
        }
    }
    lines.join("\n")
}
