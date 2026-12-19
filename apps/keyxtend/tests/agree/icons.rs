//! The board's icons: each one it draws, the shortcuts layer's cells on every page among them, resolves in `icons.toml`
//! or its key shows a text label instead; every named-key icon names a real board key, every shortcut icon a
//! shortcut on the owner's pages, and every selection keycap the module offers has its icon (moved from `kx-theme`,
//! which cannot see the board).

use crate::{designs, pages, views};
use kx_mod_keyboard::panel::CURRENT_ICON;
use kx_mod_keyboard::view::{NEXT_ICON, SHORTCUT_ICON_PREFIX};
use kx_mod_keyboard::{BoardSpec, board as boxes};
use kx_module_api::ports::SelChip;
use kx_module_api::{HostOs, SYSTEM_KEY};
use kx_theme::Themes;
use kx_ui::i18n::keys::sel_chip_id;
use std::collections::BTreeSet;

/// `icons.toml` as a table of groups, such as `keys` or `lang`.
fn icons() -> toml::Table {
    toml::Table::try_from(&Themes::shipped().unwrap().icons).unwrap()
}

/// True when icon id `id`, a group and a name such as `lang.cycle`, names a file in `icons`; an empty name draws none.
fn resolves(icons: &toml::Table, id: &str) -> bool {
    let Some((group, name)) = id.split_once('.') else {
        return false;
    };
    let file = icons.get(group).and_then(|g| g.get(name));
    file.and_then(toml::Value::as_str)
        .is_some_and(|f| !f.is_empty())
}

#[test]
fn every_icon_the_board_and_the_layer_draw_resolves_or_its_key_has_a_label() {
    let icons = icons();
    let (mut drawn, mut texts) = (BTreeSet::new(), BTreeSet::new());
    for view in designs().into_iter().flat_map(views) {
        for k in view.keys {
            let Some(icon) = &k.icon else { continue };
            let shown = resolves(&icons, icon);
            assert!(shown || k.label.is_some(), "{icon} shows nothing");
            if shown { &mut drawn } else { &mut texts }.insert(icon.clone());
        }
    }
    let sc = |id: &str| format!("{SHORTCUT_ICON_PREFIX}{id}");
    assert!(drawn.contains(&sc("copy-all")), "a chain shows its icon");
    assert!(drawn.contains(NEXT_ICON), "the Next key's chevron");
    assert!(texts.contains(&sc("f5")), "F5 shows its text");
    assert!(resolves(&icons, CURRENT_ICON), "the list's tick");
    let system = |os: HostOs| os.key_icon(SYSTEM_KEY);
    for os in [HostOs::Windows, HostOs::Linux] {
        assert!(drawn.contains(&system(os)), "{os:?}'s system key sign");
    }
    assert!(
        texts.contains(&system(HostOs::MacOs)),
        "macOS's system key shows its word (ADR-0078)"
    );
}

#[test]
fn every_named_key_icon_names_a_board_key() {
    let spec = BoardSpec::shipped().unwrap();
    let known: BTreeSet<String> = boxes(&spec, 0.0, 1.0)
        .keys
        .into_iter()
        .map(|k| k.id)
        .collect();
    let icons = Themes::shipped().unwrap().icons;
    for id in icons.keys.keys() {
        assert!(known.contains(id), "icons.toml [keys] {id} is no board key");
    }
}

/// The strip's QML takes each keycap's icon by the chip id the hub writes, and the tick once it acted.
#[test]
fn every_selection_keycap_and_its_tick_has_an_icon() {
    let icons = icons();
    let named: BTreeSet<String> = SelChip::ALL
        .map(|c| format!("chips.{}", sel_chip_id(c)))
        .into_iter()
        .chain(["chips.tick".to_owned()])
        .collect();
    for id in &named {
        assert!(resolves(&icons, id), "{id} shows nothing");
    }
    let listed = icons["chips"].as_table().map_or(0, toml::Table::len);
    assert_eq!(
        listed,
        named.len(),
        "no icon for a chip the module never offers"
    );
}

#[test]
fn every_shortcut_icon_names_a_shortcut_on_the_owners_pages() {
    let known: BTreeSet<String> = pages()
        .concat()
        .iter()
        .map(|id| id.as_str().to_owned())
        .collect();
    let icons = Themes::shipped().unwrap().icons;
    assert!(!icons.shortcuts.is_empty(), "the layer has icons");
    for id in icons.shortcuts.keys() {
        assert!(
            known.contains(id),
            "icons.toml [shortcuts] {id} is on no page"
        );
    }
}
