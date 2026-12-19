//! What every system's shortcut table must hold beside the texts and the default pages, shared by each system's test.

use crate::texts::missing;
use kx_mod_keyboard::view::SHORTCUT_NAME_PREFIX;
use kx_mod_keyboard::{KeyboardSettings, SPEC};
use kx_module_api::HostOs;
use kx_module_api::ports::{KeyName, ShortcutId, ShortcutInfo};
use kx_ui::i18n::keys::{KEYNAME, LABEL};
use kx_ui::{I18n, LANGS};
use std::collections::BTreeSet;

/// Ids whose plain name is a Windows product, so each other system needs its own (ADR-0065).
#[cfg(not(windows))]
const OWN_NAMES: [&str; 3] = ["file-explorer", "lock-pc", "task-manager"];

/// The ids on the default pages that `known` lacks.
pub fn off_pages(known: &[ShortcutInfo]) -> Vec<String> {
    let known: BTreeSet<&ShortcutId> = known.iter().map(|s| &s.id).collect();
    let pages = SPEC
        .defaults_as::<KeyboardSettings>()
        .unwrap()
        .shortcut_pages;
    let ids: Vec<&ShortcutId> = pages.iter().flatten().collect();
    assert!(!ids.is_empty(), "the owner's pages");
    let lacking = ids.into_iter().filter(|id| !known.contains(id));
    lacking.map(|id| id.as_str().to_owned()).collect()
}

/// Fails unless every id of `known` has its name, and every key it sends reads, in every language on `host`.
pub fn all_read(known: &[ShortcutInfo], host: HostOs) {
    let wanted: BTreeSet<String> = known
        .iter()
        .map(|s| format!("{SHORTCUT_NAME_PREFIX}{}", s.id.as_str()))
        .collect();
    assert!(!wanted.is_empty(), "the {host:?} table");
    assert_eq!(missing(&wanted), Vec::new());
    let steps = known.iter().flat_map(|s| &s.steps);
    let names: BTreeSet<&KeyName> = steps.flat_map(|s| s.held.iter().chain([&s.key])).collect();
    assert!(!names.is_empty(), "the {host:?} table");
    for l in &LANGS {
        let t = I18n::new(l, host);
        let unread: Vec<&&KeyName> = names.iter().filter(|n| !reads(&t, n)).collect();
        assert!(unread.is_empty(), "{}: {unread:?}", l.tag);
    }
}

/// Fails unless each id of `known` whose plain name is a Windows product has `host`'s own in every language.
#[cfg(not(windows))]
pub fn own_names(known: &[ShortcutInfo], host: HostOs) {
    let ids: Vec<&str> = known.iter().map(|s| s.id.as_str()).collect();
    for l in &LANGS {
        let t = I18n::new(l, host);
        let here = OWN_NAMES.iter().filter(|id| ids.contains(id));
        let own = here.map(|id| format!("{SHORTCUT_NAME_PREFIX}{}", host.own(id)));
        let lacking: Vec<String> = own.filter(|k| !t.has(k)).collect();
        assert_eq!(lacking, Vec::<String>::new(), "{}", l.tag);
    }
}

/// True when language `t` itself reads key name `n`: by its own label or key-name text, or as the name itself.
fn reads(t: &I18n, n: &KeyName) -> bool {
    let own = [LABEL, KEYNAME].map(|g| format!("{g}.{}", n.as_str()));
    let itself = t.key_name(n) == Some(n.as_str().to_ascii_uppercase());
    own.iter().any(|k| t.has(k)) || itself
}
