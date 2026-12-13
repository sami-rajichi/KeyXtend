//! The shortcuts agree with the Linux table as the Windows one does: every id on the default pages has a Linux entry
//! where the desktop has the shortcut, every id has its name in English, French and Arabic, a name that is a Windows
//! product has Linux's own, and every key name Linux sends reads in all three.

use crate::texts::missing;
use kx_mod_keyboard::view::SHORTCUT_NAME_PREFIX;
use kx_mod_keyboard::{KeyboardSettings, SPEC};
use kx_module_api::HostOs;
use kx_module_api::ports::{KeyName, ShortcutId, ShortcutInfo, Shortcuts};
use kx_platform_linux::Desktop;
use kx_platform_linux::shortcuts::LinuxShortcuts;
use kx_ui::i18n::keys::{KEYNAME, LABEL};
use kx_ui::{I18n, LANGS};
use std::collections::BTreeSet;

/// The desktops the table names.
const DESKTOPS: [Desktop; 3] = [Desktop::Gnome, Desktop::Kde, Desktop::Other];

/// Default-page ids GNOME binds no key to, so its list leaves them out.
const GNOME_LACKS: [&str; 2] = ["show-desktop", "task-manager"];

/// Ids whose plain name is a Windows product, so Linux needs its own (ADR-0065).
const OWN_NAMES: [&str; 3] = ["file-explorer", "lock-pc", "task-manager"];

/// Every shortcut `desktop` has, with its steps.
fn linux(desktop: Desktop) -> Vec<ShortcutInfo> {
    LinuxShortcuts::new(desktop).known()
}

/// Every id any desktop has.
fn all_ids() -> BTreeSet<ShortcutId> {
    DESKTOPS.into_iter().flat_map(linux).map(|s| s.id).collect()
}

/// True when language `t` itself reads key name `n`: by its own label or key-name text, or as the name itself.
fn reads(t: &I18n, n: &KeyName) -> bool {
    let own = [LABEL, KEYNAME].map(|g| format!("{g}.{}", n.as_str()));
    let itself = t.key_name(n) == Some(n.as_str().to_ascii_uppercase());
    own.iter().any(|k| t.has(k)) || itself
}

#[test]
fn every_id_on_the_default_pages_has_a_linux_entry_where_the_desktop_has_it() {
    let pages = SPEC
        .defaults_as::<KeyboardSettings>()
        .unwrap()
        .shortcut_pages;
    let ids: Vec<&ShortcutId> = pages.iter().flatten().collect();
    assert!(!ids.is_empty(), "the owner's pages");
    for (desktop, lacks) in [(Desktop::Kde, &[][..]), (Desktop::Gnome, &GNOME_LACKS[..])] {
        let known: BTreeSet<ShortcutId> = linux(desktop).into_iter().map(|s| s.id).collect();
        let lacking: Vec<&str> = ids
            .iter()
            .copied()
            .filter(|id| !known.contains(*id))
            .map(ShortcutId::as_str)
            .collect();
        assert_eq!(lacking, lacks, "{desktop:?}");
    }
}

#[test]
fn every_id_linux_knows_has_its_name_in_every_language() {
    let wanted: BTreeSet<String> = all_ids()
        .iter()
        .map(|id| format!("{SHORTCUT_NAME_PREFIX}{}", id.as_str()))
        .collect();
    assert!(!wanted.is_empty(), "the Linux table");
    assert_eq!(missing(&wanted), Vec::new());
}

#[test]
fn a_windows_product_name_has_linuxs_own_in_every_language() {
    let known = all_ids();
    for l in &LANGS {
        let t = I18n::new(l, HostOs::Linux);
        let own = |id: &&str| format!("{SHORTCUT_NAME_PREFIX}{}", HostOs::Linux.own(id));
        let ids = OWN_NAMES
            .iter()
            .filter(|id| known.iter().any(|k| k.as_str() == **id));
        let lacking: Vec<String> = ids.map(own).filter(|k| !t.has(k)).collect();
        assert_eq!(lacking, Vec::<String>::new(), "{}", l.tag);
    }
}

#[test]
fn every_key_name_linux_sends_reads_in_every_language() {
    let steps = DESKTOPS.into_iter().flat_map(linux).flat_map(|s| s.steps);
    let names: BTreeSet<KeyName> = steps
        .flat_map(|s| s.held.into_iter().chain([s.key]))
        .collect();
    assert!(!names.is_empty(), "the Linux table");
    for l in &LANGS {
        let t = I18n::new(l, HostOs::Linux);
        let unread: Vec<&str> = names
            .iter()
            .filter(|n| !reads(&t, n))
            .map(KeyName::as_str)
            .collect();
        assert_eq!(unread, Vec::<&str>::new(), "{}", l.tag);
    }
}
