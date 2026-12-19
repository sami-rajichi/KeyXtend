//! The limits and temp names every system shares, and one cloud folder of an adapter's table, read and checked.

use kx_module_api::ports::{PlaceError, box_file, is_box_name};
use serde::Deserialize;
use std::path::{Component, Path};
use std::sync::LazyLock;

/// The shared rules, compiled in so they are never read from disk.
const TEXT: &str = include_str!("../places.toml");

/// The shipped rules; a test proves they read, and any other lists and writes nothing.
static SHIPPED: LazyLock<Option<Rules>> = LazyLock::new(|| Rules::parse(TEXT));

/// What Windows reads as a separator or a drive, refused everywhere so a table means the same on every system.
const NOT_IN_A_NAME: [char; 2] = ['\\', ':'];

/// Whether `name` is one plain name, with no separator, drive or `..`.
#[must_use]
pub fn one_name(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    !name.contains(NOT_IN_A_NAME)
        && matches!((parts.next(), parts.next()), (Some(Component::Normal(n)), None) if n == name)
}

/// The shared limits and temp names (`places.toml`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    /// The most entries a folder list gives.
    pub(super) max_listed: usize,
    /// The most subfolders a find looks in per place.
    pub(super) max_subfolders: usize,
    /// Starts a temp file's name, before the box's file name.
    temp_start: String,
    /// Comes before the process id and before the count in a temp file's name.
    temp_gap: String,
    /// Ends a temp file's name.
    pub(super) temp_end: String,
    /// How old another process's temp file is, in seconds, before a write deletes it.
    pub(super) temp_stale_s: u64,
}

impl Rules {
    /// The shipped rules.
    ///
    /// # Errors
    /// `Io` when they do not read, which a test rules out.
    pub fn shipped() -> Result<&'static Self, PlaceError> {
        SHIPPED.as_ref().ok_or(PlaceError::Io)
    }

    /// The rules in `text`; `None` when they do not read, a limit is 0, or a temp name is no plain name.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let rules: Self = toml::from_str(text).ok()?;
        let limits = rules.max_listed > 0 && rules.max_subfolders > 0 && rules.temp_stale_s > 0;
        (limits && rules.temp_ok()).then_some(rules)
    }

    /// Whether temp names are plain names and never box names, with a gap no digit can be taken for.
    fn temp_ok(&self) -> bool {
        let temp = self.temp_name(0, 0);
        let gap = !self.temp_gap.is_empty() && !self.temp_gap.bytes().any(|b| b.is_ascii_digit());
        gap && one_name(&temp) && !is_box_name(&temp)
    }

    /// The temp file name of write `n` of process `pid`.
    #[must_use]
    pub fn temp_name(&self, pid: u32, n: u64) -> String {
        let (gap, end) = (&self.temp_gap, &self.temp_end);
        format!("{}{gap}{pid}{gap}{n}{end}", self.temp_head())
    }

    /// The process whose temp file `name` is; `None` for a name of another shape.
    pub(super) fn temp_owner(&self, name: &str) -> Option<u32> {
        let (head, gap) = (self.temp_head(), &self.temp_gap);
        let middle = name.strip_prefix(&head)?.strip_prefix(gap.as_str())?;
        let (pid, n) = middle
            .strip_suffix(&self.temp_end)?
            .split_once(gap.as_str())?;
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        (digits(pid) && digits(n)).then(|| pid.parse().ok())?
    }

    /// What every temp file's name starts with: the table's start and the box's file name.
    fn temp_head(&self) -> String {
        format!("{}{}", self.temp_start, box_file())
    }
}

/// One cloud folder: an environment variable's folder or a labelled drive, the folders below it, and its shown name.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cloud {
    /// Its shown name; `None` shows the folder's own name.
    pub name: Option<String>,
    /// The environment variable that holds the base folder.
    pub env: Option<String>,
    /// The label of the drive that is the base folder.
    pub label: Option<String>,
    /// The folders below the base, outermost first.
    #[serde(default)]
    pub parts: Vec<String>,
}

impl Cloud {
    /// Whether it has one base, a plain name for each part, and a shown name that is not empty.
    #[must_use]
    pub fn valid(&self) -> bool {
        let filled = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.is_empty());
        let one_base = filled(&self.env) != filled(&self.label);
        let none_blank = [&self.name, &self.env, &self.label]
            .iter()
            .all(|v| v.as_deref() != Some(""));
        one_base && none_blank && self.parts.iter().all(|p| one_name(p))
    }
}
