//! The layout source on Linux (P15): the user's layouts from the desktop (GNOME's input sources, KDE's kxkbrc) with
//! X11's XKB names as the fallback, each one's keys compiled by xkbcommon, the one in front from the XKB state or
//! GNOME's order, and the pick through KDE's D-Bus, GNOME's own switch binding or X11's group lock. The tables,
//! parsers, labels and the source's routing are tested everywhere.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        unused_imports,
        reason = "Only the Linux source runs this logic; tests cover it everywhere."
    )
)]

mod chars;
#[cfg(target_os = "linux")]
mod desk;
mod fresh;
mod gnome;
mod names;
pub(crate) mod ports;
mod ready;
mod source;
#[cfg(target_os = "linux")]
pub(crate) mod xkb;

pub(crate) use chars::{key_chars, types_any};
pub(crate) use names::Name;
pub use source::LinuxLayouts;

use kx_module_api::ports::LangFacts;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::LazyLock;

/// The table's text.
const TEXT: &str = include_str!("layouts.toml");

/// The shipped table; a test proves it reads, and one that does not leaves no layout installed.
pub(crate) static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The layouts table (`layouts.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    /// The characters a layout or variant name may hold.
    pub name_chars: String,
    pub x11: X11,
    pub gnome: Gnome,
    pub kde: Kde,
    pub config: Config,
    pub limits: Limits,
    /// Each XKB layout's language, by layout name.
    pub langs: BTreeMap<String, Lang>,
}

/// X11's XKB names property and version.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct X11 {
    pub names: String,
    pub split: String,
    pub option_mark: String,
    pub major: u16,
    pub minor: u16,
}

/// GNOME's input sources and their order through the settings portal, and its switch bindings.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gnome {
    pub bus: String,
    pub path: String,
    pub interface: String,
    pub read: String,
    pub schema: String,
    pub key: String,
    pub xkb: String,
    pub variant_mark: String,
    pub mru: String,
    pub forward: Binding,
    pub backward: Binding,
}

/// One of GNOME's switch bindings: the keysyms held in order, and the one tapped among them.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    pub held: Vec<u32>,
    pub key: u32,
}

/// KDE's kxkbrc and its layouts on D-Bus.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Kde {
    pub file: String,
    pub section: String,
    pub use_key: String,
    pub yes: String,
    pub layouts: String,
    pub variants: String,
    pub split: String,
    pub bus: String,
    pub path: String,
    pub interface: String,
    pub set: String,
    pub get: String,
}

/// The user's config folder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    pub var: String,
    pub home: String,
    pub fallback: String,
}

/// The D-Bus wait, how long the list and a predicted GNOME order are kept, and the config file's size.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Limits {
    pub timeout_ms: u64,
    pub list_ms: u64,
    pub mru_ms: u64,
    pub max_bytes: u64,
}

/// One XKB layout's language and names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lang {
    pub iso: String,
    pub native: String,
    pub name: String,
    #[serde(default)]
    pub rtl: bool,
    #[serde(default)]
    pub variants: BTreeMap<String, Variant>,
}

/// A variant's row: its own name, or a whole row of its own when it types another language than its layout.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Variant {
    Name(String),
    Own(Box<Lang>),
}

impl Lang {
    /// The facts of this layout with `variant`: the variant's own row or name when it has one.
    fn facts(&self, variant: &str) -> LangFacts {
        let layout = match self.variants.get(variant) {
            Some(Variant::Own(own)) => return own.facts(""),
            Some(Variant::Name(name)) => name,
            None => &self.name,
        };
        LangFacts {
            iso: self.iso.clone(),
            native: self.native.clone(),
            layout: layout.clone(),
            rtl: self.rtl,
        }
    }
}

impl Table {
    /// The user's config folder from the variables `var` reads: the table's variable when it names an absolute folder,
    /// else its fallback in the home folder; `None` when neither is absolute.
    pub(crate) fn config_dir(&self, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
        let c = &self.config;
        let absolute = |v: OsString| Some(PathBuf::from(v)).filter(|p| p.is_absolute());
        let own = var(&c.var).and_then(absolute);
        own.or_else(|| var(&c.home).and_then(absolute).map(|h| h.join(&c.fallback)))
    }

    /// The language facts of `name`: the table's row, or its variant's own; a layout not listed gives its XKB name as
    /// its code and name, so the language key still shows it.
    pub(crate) fn facts(&self, name: &Name) -> LangFacts {
        let Some(lang) = self.langs.get(&name.layout) else {
            return LangFacts {
                iso: name.layout.clone(),
                layout: name.layout.clone(),
                ..LangFacts::default()
            };
        };
        lang.facts(&name.variant)
    }
}

#[cfg(test)]
mod tests;
