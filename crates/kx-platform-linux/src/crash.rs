//! Crash files on Linux (P14), which could hold text a person typed: the kernel leaves all of our memory out of them.

use serde::Deserialize;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::LazyLock;

/// Where the kernel reads what a crash file holds, and the number for nothing.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    filter: PathBuf,
    none: String,
}

const TEXT: &str = include_str!("crash.toml");
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// Keeps the memory of this process, and of each one it starts from now on, out of the system's crash files.
///
/// # Errors
/// The kernel's own when it refuses, as one built without crash files does.
pub fn keep_private() -> io::Result<()> {
    let table = TABLE.as_ref().ok_or(ErrorKind::InvalidData)?;
    std::fs::write(&table.filter, &table.none)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn a_child_leaves_its_memory_out_too() {
        keep_private().unwrap();
        let filter = &TABLE.as_ref().unwrap().filter;
        let child = Command::new("cat").arg(filter).output().unwrap();
        let kept = String::from_utf8(child.stdout).unwrap();
        assert_eq!(u32::from_str_radix(kept.trim(), 16), Ok(0), "{kept}");
    }
}
