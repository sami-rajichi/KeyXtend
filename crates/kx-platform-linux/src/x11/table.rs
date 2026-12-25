//! The X11 table (`x11.toml`): EWMH and ICCCM names and numbers, compiled in so it is never read from disk.

use serde::Deserialize;
use std::sync::LazyLock;

/// The table's text.
const TEXT: &str = include_str!("../x11.toml");

/// The shipped table; a test proves it parses, and one that does not leaves the guard and the screens refused.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// Names each atom once: `Names` as the table spells them, `Atoms` as one connection numbers them, and the order a
/// connection asks for them in.
macro_rules! atoms {
    (one: $($one:ident),+; many: $($many:ident),+) => {
        /// The atom names, interned at each connection.
        #[derive(Debug, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub(crate) struct Names {
            $(pub $one: String,)+
            $(pub $many: Vec<String>,)+
        }

        /// The atoms `Names` gives on one connection.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub(crate) struct Atoms {
            $(pub $one: u32,)+
            $(pub $many: Vec<u32>,)+
        }

        impl Names {
            /// Every name, in the order `Atoms::of` takes their atoms.
            pub(crate) fn all(&self) -> Vec<&str> {
                let mut all = vec![$(self.$one.as_str(),)+];
                $(all.extend(self.$many.iter().map(String::as_str));)+
                all
            }
        }

        impl Atoms {
            /// The atoms `got` gives, one for each of `names.all()` in turn; `None` when one is missing.
            pub(crate) fn of(names: &Names, got: &[u32]) -> Option<Self> {
                let mut left = got.iter().copied();
                let mut next = || left.next();
                Some(Self {
                    $($one: next()?,)+
                    $($many: names.$many.iter().map(|_| next()).collect::<Option<_>>()?,)+
                })
            }
        }
    };
}

atoms!(
    one: check, supported, stacking, active, restack, state, hidden, kind, pid, name, on_desktop, frame, shadow,
        workarea, geometry, desktop, gtk_workareas, protocols, take_focus, resources, utf8,
        desktop_file, gtk_app;
    many: keep, untypable, higher_states, higher_kinds
);

/// The whole table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    /// The atom names.
    pub atoms: Names,
    /// Our windows' classes.
    pub class: Class,
    /// EWMH request numbers.
    pub ewmh: Ewmh,
    /// ICCCM field numbers.
    pub icccm: Icccm,
    /// The X resources' DPI line.
    pub resources: Resources,
    /// The settings manager.
    pub settings: Settings,
    /// Mutter's per-monitor work areas.
    pub gtk: Gtk,
    /// Read limits.
    pub limits: Limits,
    /// Refusal codes.
    pub codes: Codes,
}

/// Our windows' classes, where one differs from what Qt gives them all.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Class {
    /// The Settings window's, after its own desktop file.
    pub settings: String,
}

/// EWMH request numbers.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Ewmh {
    /// A request's source indication.
    pub source: u32,
    /// `_NET_WM_STATE`'s add action.
    pub add: u32,
    /// The desktop number of a window on every desktop.
    pub every: u32,
}

/// ICCCM field numbers.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Icccm {
    /// The fields in `WM_HINTS`.
    pub hints_len: usize,
    /// The flag that marks the input hint as set.
    pub input_flag: u32,
}

/// The X resources' DPI line, and what a new scale asks for.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Resources {
    /// The start of the line that holds the DPI.
    pub dpi: String,
    /// How long after a new DPI our windows are nudged, in ms.
    pub nudge_ms: u64,
}

/// The settings manager, by its XSETTINGS names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    /// The selection the manager owns.
    pub owner: String,
    /// The property on its window that holds its list.
    pub list: String,
    /// The list's entry that gives the DPI.
    pub dpi: String,
}

/// Mutter's per-monitor work areas.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gtk {
    /// The name of a desktop's list, before the desktop's number.
    pub workareas: String,
}

/// Read limits.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Limits {
    /// The most 32-bit units one property read takes.
    pub read_longs: u32,
}

/// Refusal codes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Codes {
    /// The X server is gone or never answered.
    pub lost: i32,
    /// X's error for a window that no longer exists.
    pub gone: i32,
}

#[cfg(test)]
mod tests;
