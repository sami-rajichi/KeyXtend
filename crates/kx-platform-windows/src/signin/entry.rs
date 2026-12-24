//! The entry that starts a program at sign-in (ADR-0110), from `signin.toml`: where it goes, what it says, and how any
//! other entry starts the same program. `cargo xtask` includes this file by its path, so every writer gives one form.

use kx_platform::ui::SIGN_IN_FLAG;
use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("../signin.toml");
/// What stands for the program's path and the flag in the table's command.
const PROGRAM: &str = "{program}";
const FLAG: &str = "{flag}";

/// The shipped table; a test proves it reads, and one that does not hides the row.
pub(super) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The table (`signin.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    /// The value's name in both keys.
    pub value: String,
    command: String,
    pub keys: Keys,
    pub limits: Limits,
}

/// The two keys, the same under each hive.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Keys {
    /// The programs started at sign-in.
    pub run: String,
    /// The marks of the Startup page.
    pub marks: String,
}

/// How a mark and an entry read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Limits {
    /// The bit of a mark's first byte that means off.
    pub off_bit: u8,
    /// The longest mark read.
    pub mark_bytes: usize,
    /// The longest entry Windows runs, with its ending null.
    pub units: usize,
}

/// One entry, as it stands in the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The key under either hive.
    pub key: String,
    /// The value's name.
    pub value: String,
    /// The value's text, which starts the program with `SIGN_IN_FLAG`.
    pub command: String,
}

/// The entry that starts `program` at sign-in; `None` when the shipped table does not read, which a test rules out.
#[must_use]
pub fn of(program: &str) -> Option<Entry> {
    let t = TABLE.as_ref()?;
    Some(Entry {
        key: t.keys.run.clone(),
        value: t.value.clone(),
        command: t.command(program, SIGN_IN_FLAG),
    })
}

impl Table {
    /// The command that starts `program` with `flag`.
    fn command(&self, program: &str, flag: &str) -> String {
        self.command.replace(FLAG, flag).replace(PROGRAM, program)
    }

    /// How the entry `text` starts `program`, quoted or not, in any letter case, as paths have none: true with our
    /// flag, false without it; `None` when it starts another program.
    pub fn flagged(&self, text: &str, program: &str) -> Option<bool> {
        let text = text.trim().to_lowercase();
        let quoted = self.command(program, "");
        let args = [quoted.trim(), program]
            .iter()
            .find_map(|head| text.strip_prefix(&head.to_lowercase()))?;
        let ends = args.is_empty() || args.starts_with(char::is_whitespace);
        ends.then(|| args.split_whitespace().any(|a| a == SIGN_IN_FLAG))
    }
}
