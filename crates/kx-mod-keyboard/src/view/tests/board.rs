//! The board as the UI draws it: cells, names and icons, dimmed, checkable and repeating keys, and its rules.

use super::*;

#[test]
fn every_key_is_a_cell_the_ui_insets_by_the_themes_gap() {
    let v = board_view(&spec(), &settings(), 1.25, HOST);
    let b = board(&spec(), 0.0, 1.25);
    assert_eq!(v.keys.len(), b.keys.len());
    for (view, cell) in v.keys.iter().zip(&b.keys) {
        assert_eq!((view.id.as_str(), view.cell), (cell.id.as_str(), cell.cell));
    }
    let pad = v.dpad.as_ref().map(|d| d.area);
    assert_eq!((v.plate, v.bar, pad), (b.plate, b.bar, Some(b.dpad)));
    assert!(v.keys.iter().any(|k| k.id == "c-0x0056"), "the ISO key");
}

#[test]
fn named_keys_carry_translation_and_icon_keys_and_character_keys_none() {
    let v = board_view(&spec(), &settings(), 1.0, HOST);
    let esc = key(&v, "esc");
    assert_eq!(esc.name.as_deref(), Some("key.esc"));
    assert_eq!(esc.label.as_deref(), Some("label.esc"));
    assert_eq!(esc.icon.as_deref(), Some("keys.esc"));
    let q = key(&v, "c-0x0010");
    assert!(q.name.is_none() && q.label.is_none() && q.icon.is_none());
    let space = key(&v, "space");
    assert_eq!(space.name.as_deref(), Some("key.space"));
    assert!(
        space.label.is_none() && space.icon.is_none(),
        "it shows the language"
    );
}

/// ADR-0065: the system key, the Win latch, shows its host's `[system_key]` icon; its names and Ctrl's and Alt's stay
/// plain keys, which the UI reads per host, and no other key changes. The icon rule reads the id, so the latch's id is
/// pinned to `SYSTEM_KEY`.
#[test]
fn the_system_key_shows_its_hosts_icon_and_nothing_else_changes() {
    let boxes = board(&spec(), 0.0, 1.0).keys;
    let win = |k: &&crate::geom::KeyBox| matches!(k.role, Role::Latch(r) if r.latch == Latch::Win);
    let wins: Vec<&str> = boxes.iter().filter(win).map(|k| k.id.as_str()).collect();
    assert_eq!(wins, [SYSTEM_KEY], "the Win latch is the system key");
    let others = |v: &BoardView| -> Vec<KeyView> {
        v.keys
            .iter()
            .filter(|k| k.id != SYSTEM_KEY)
            .cloned()
            .collect()
    };
    let windows = board_view(&spec(), &settings(), 1.0, HostOs::Windows);
    for host in HostOs::ALL {
        let v = board_view(&spec(), &settings(), 1.0, host);
        let k = key(&v, SYSTEM_KEY);
        let icon = format!("{SYSTEM_ICON_PREFIX}{}", host.name());
        assert_eq!(k.icon.as_deref(), Some(icon.as_str()), "{host:?}");
        assert_eq!(
            (k.label.as_deref(), k.name.as_deref()),
            (Some("label.win"), Some("key.win"))
        );
        for id in ["ctrl", "alt"] {
            let names = (key(&v, id).label.clone(), key(&v, id).name.clone());
            assert_eq!(
                names,
                (Some(format!("label.{id}")), Some(format!("key.{id}")))
            );
        }
        assert_eq!(others(&v), others(&windows), "{host:?}");
    }
    assert_eq!(SYSTEM_ICON_PREFIX, "system_key.", "icons.toml's group");
}

#[test]
fn later_side_keys_are_dimmed_and_say_they_come_later() {
    let mut s = spec();
    let fill = s.side.iter_mut().find(|k| k.id == "fill").unwrap();
    fill.role = Role::Later;
    let v = board_view(&s, &settings(), 1.0, HOST);
    let later = key(&v, "fill");
    assert!(later.dim && later.side);
    assert_eq!(later.tip, Some(LATER_TIP));
    let shipped = board_view(&spec(), &settings(), 1.0, HOST);
    for id in ["snip", "settings"] {
        let k = key(&shipped, id);
        assert!(!k.dim && k.tip.is_none(), "{id} left later");
    }
    let esc = key(&v, "esc");
    assert!(!esc.dim && esc.tip.is_none());
}

#[test]
fn only_latches_caps_lock_and_the_side_keys_that_turn_a_mode_on_are_checkable() {
    let v = board_view(&spec(), &settings(), 1.0, HOST);
    let checkable: Vec<&str> = v
        .keys
        .iter()
        .filter(|k| k.checkable)
        .map(|k| k.id.as_str())
        .collect();
    let want = ["caps", "shift", "rshift", "ctrl", "win", "alt", "altgr"];
    let side = ["rclick", "grab", "shortcuts", "mic", "clip", "snip", "fill"];
    assert_eq!(checkable, [want.as_slice(), &side].concat());
}

#[test]
fn the_hidden_layer_leaves_the_board_as_it_is_and_no_key_names_steps() {
    let v = board_view(&spec(), &settings(), 1.0, HOST);
    assert!(!v.layer);
    assert!(
        v.keys
            .iter()
            .all(|k| !k.icon_only && !k.dots && k.steps.is_empty())
    );
    for id in ["shortcuts", "power", "clip", "fill"] {
        let k = key(&v, id);
        assert!(
            !k.dim && k.tip.is_none() && !k.repeat,
            "{id}: its state dims it"
        );
    }
}

#[test]
fn the_language_keys_icon_follows_its_design() {
    let mut s = settings();
    let icon = |s: &KeyboardSettings| key(&board_view(&spec(), s, 1.0, HOST), "lang").icon.clone();
    assert_eq!(icon(&s), None, "the Carousel shows names");
    s.lang_key = LangKey::Cycle;
    assert_eq!(icon(&s).as_deref(), Some(CYCLE_ICON));
    s.lang_key = LangKey::List;
    assert_eq!(icon(&s).as_deref(), Some(LIST_ICON));
}

#[test]
fn the_board_carries_the_size_rules_the_relabel_time_and_the_bubble_corner() {
    let s = settings();
    let v = board_view(&spec(), &s, 1.25, HOST);
    assert_eq!((v.size, v.preset), (1.25, Some(1)));
    assert_eq!(v.presets, s.presets);
    assert_eq!((v.relabel_ms, v.lang_key), (s.relabel_ms, s.lang_key));
    assert_eq!(v.bubble_corner, s.bubble_corner);
}

#[test]
fn the_board_marks_the_keys_that_repeat_and_carries_the_hold_times() {
    let s = settings();
    let v = board_view(&spec(), &s, 1.0, HOST);
    let marked: HashSet<String> = v
        .keys
        .iter()
        .filter(|k| k.repeat)
        .map(|k| k.id.clone())
        .collect();
    assert_eq!(marked, spec().repeating());
    let times = (v.repeat_delay_ms, v.repeat_every_ms);
    assert_eq!(times, (s.repeat_delay_ms, s.repeat_every_ms));
    let off = KeyboardSettings { repeat: false, ..s };
    let v = board_view(&spec(), &off, 1.0, HOST);
    assert!(
        v.keys.iter().all(|k| !k.repeat),
        "repeat off: every key clicks"
    );
}
