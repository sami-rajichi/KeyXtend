//! The system look on Linux (P15): the XDG settings portal's appearance, read at start and followed through its change
//! signal, and the display language from the locale variables. Reading the portal's values and the locale is pure and
//! tested everywhere; the bus side is Linux-only.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux look reads the portal; tests cover the rules everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod portal;

#[cfg(target_os = "linux")]
pub use portal::LinuxLook;

use kx_platform::ui::{Accent, Rgba, SysLook};
use serde::Deserialize;
use std::ffi::OsString;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("look.toml");

/// The shipped table; a test proves it reads, and one that does not leaves the default look.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The look table (`look.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    portal: Portal,
    keys: Keys,
    values: Values,
    locale: Locale,
    codes: Codes,
    wait_ms: u64,
}

/// The settings portal's names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Portal {
    bus: String,
    path: String,
    interface: String,
    read_all: String,
    changed: String,
    namespace: String,
}

/// The appearance keys read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Keys {
    scheme: String,
    accent: String,
    motion: String,
}

/// The values that turn dark and reduced motion on.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Values {
    dark: u32,
    reduced: u32,
}

/// The locale variables and how a locale reads.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Locale {
    vars: Vec<String>,
    list: String,
    region: String,
    joiner: String,
    ends: Vec<String>,
    plain: Vec<String>,
}

/// The watch's refusal code.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    lost: i32,
}

impl Table {
    /// Each bus call's limit, and the longest the watch's start waits.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }
}

/// What the portal said for one key, as the bus side reads it.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Said {
    /// An unsigned number (`u`).
    Number(u32),
    /// Three doubles (`(ddd)`).
    Colour([f64; 3]),
    /// Any other value.
    Other,
}

/// The appearance the portal told so far, each value as it said it; anything unknown reads as no preference.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct Prefs {
    scheme: u32,
    accent: Option<[f64; 3]>,
    motion: u32,
}

impl Prefs {
    /// Takes `said` for `key`; false for a key the look does not read.
    fn hear(&mut self, t: &Table, key: &str, said: Said) -> bool {
        let number = match said {
            Said::Number(n) => n,
            Said::Colour(_) | Said::Other => 0,
        };
        let k = &t.keys;
        if key == k.scheme {
            self.scheme = number;
        } else if key == k.motion {
            self.motion = number;
        } else if key == k.accent {
            self.accent = match said {
                Said::Colour(c) => Some(c),
                Said::Number(_) | Said::Other => None,
            };
        } else {
            return false;
        }
        true
    }

    /// The look these values give; high contrast names no colours here, and the pointer keeps its default size.
    fn look(&self, t: &Table) -> SysLook {
        SysLook {
            dark: self.scheme == t.values.dark,
            accent: self.accent.and_then(accent),
            contrast: None,
            anim_off: self.motion == t.values.reduced,
            pointer_px: SysLook::POINTER_PX,
        }
    }
}

/// The accent the portal's sRGB gives, for both modes as libadwaita's `accent_bg_color` is one colour in each; `None`
/// when a part is out of [0, 1], as the portal asks. The theme keeps it only where it reads well.
fn accent(rgb: [f64; 3]) -> Option<Accent> {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Each part is checked to lie in [0, 1] first, so the rounded byte fits."
    )]
    let byte = |c: f64| (c * f64::from(u8::MAX)).round() as u8;
    if !rgb.iter().all(|c| (0.0..=1.0).contains(c)) {
        return None;
    }
    let fill: Rgba = [byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), u8::MAX];
    Some(Accent {
        on_light: fill,
        on_dark: fill,
    })
}

/// The display language as a BCP-47 tag from the variables `var` reads, in the table's order; empty when none names
/// one.
fn language(t: &Table, var: impl Fn(&str) -> Option<OsString>) -> String {
    let l = &t.locale;
    l.vars
        .iter()
        .filter_map(|name| var(name))
        .find_map(|value| tag(l, value.to_str()?))
        .unwrap_or_default()
}

/// The tag `value` names: its first locale, cut at the codeset or modifier, with the joiner between language and
/// territory.
fn tag(l: &Locale, value: &str) -> Option<String> {
    let first = value.split(l.list.as_str()).next()?;
    let ends = |c: char| l.ends.iter().any(|e| e.contains(c));
    let base = first.split(ends).next()?;
    if base.is_empty() || l.plain.iter().any(|p| p == base) {
        return None;
    }
    let tag = base.replace(l.region.as_str(), &l.joiner);
    let part = |c: char| c.is_ascii_alphanumeric() || l.joiner.contains(c);
    tag.chars().all(part).then_some(tag)
}

#[cfg(test)]
mod tests;
