//! The worker's start table (`worker.toml`): pure, so tested everywhere.

use serde::Deserialize;
use std::ffi::{OsStr, OsString};
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("../worker.toml");

/// The shipped table; tests prove it reads.
pub(super) static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| {
    let table = Table::parse(TEXT);
    if table.is_none() {
        tracing::warn!("the worker's start table does not parse or names a banned variable");
    }
    table
});

/// How the worker starts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    pub program: String,
    pub null: String,
    keep: Vec<String>,
    path: Var,
    banned: Vec<String>,
    pub proc: Proc,
}

/// A variable and its value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Var {
    name: String,
    value: String,
}

/// Where Linux tells about a process.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Proc {
    pub root: String,
    pub status: String,
    pub reduced: String,
    pub peak: String,
}

impl Table {
    /// Reads `text`; `None` when it does not parse or keeps the search path or a name with a banned start.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let t: Self = toml::from_str(text).ok()?;
        let banned = |name: &String| t.banned.iter().any(|b| name.starts_with(b.as_str()));
        let odd = t.keep.iter().any(|n| banned(n) || *n == t.path.name);
        (!odd && !t.program.is_empty()).then_some(t)
    }

    /// The worker's variables: each of `ours` the table keeps, and the search path as the table says.
    pub(super) fn vars(
        &self,
        ours: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Vec<(OsString, OsString)> {
        let kept = |name: &OsStr| self.keep.iter().any(|k| name == k.as_str());
        let path = (
            self.path.name.clone().into(),
            self.path.value.clone().into(),
        );
        let ours = ours.into_iter().filter(|(name, _)| kept(name));
        ours.chain([path]).collect()
    }
}

/// The number the line that starts with `name` holds in a process's `status` file.
pub(super) fn number(status: &str, name: &str) -> Option<u64> {
    let rest = status.lines().find_map(|l| l.strip_prefix(name))?;
    rest.split_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> &'static Table {
        SHIPPED.as_ref().expect("worker.toml reads")
    }

    #[test]
    fn the_worker_gets_the_kept_variables_and_the_system_s_search_path_alone() {
        let ours = [
            ("HOME", "/home/alex"),
            ("PATH", "/evil"),
            ("LD_PRELOAD", "/evil.so"),
            ("SECRET_TOKEN", "x"),
        ];
        let ours = ours.map(|(n, v)| (OsString::from(n), OsString::from(v)));
        let want = [("HOME", "/home/alex"), ("PATH", "/usr/bin:/bin")];
        assert_eq!(table().vars(ours), want.map(|(n, v)| (n.into(), v.into())));
    }

    #[test]
    fn a_table_that_keeps_a_loader_s_variable_or_the_search_path_is_refused() {
        for name in ["LD_LIBRARY_PATH", "DYLD_INSERT_LIBRARIES", "PATH"] {
            let text = TEXT.replace("\"HOME\"", &format!("\"{name}\""));
            assert!(Table::parse(&text).is_none(), "{name}");
        }
    }

    #[test]
    fn a_status_line_gives_its_number() {
        let status = "Name:\tcat\nVmHWM:\t    2048 kB\nNoNewPrivs:\t1\n";
        assert_eq!(number(status, "VmHWM:"), Some(2048));
        assert_eq!(number(status, "NoNewPrivs:"), Some(1));
        assert_eq!(number(status, "Seccomp:"), None);
    }
}
