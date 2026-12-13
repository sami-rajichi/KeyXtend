//! The layouts' table, names, ids, facts and key labels, with no X server or desktop.

mod fresh;
mod gnome;
#[cfg(target_os = "linux")]
mod golden;
mod ready;
mod source;

use super::names::{from_gnome, from_kxkbrc, from_x11, split};
use super::*;
use crate::keymap::tests::{Kind, bare, dead, group, keymap, sym};
use crate::keymap::{Keymap, Rmlvo, TABLE as KEYMAP};
use kx_module_api::ports::{KeyChars, Slot};
use std::ffi::OsString;

fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

fn name(layout: &str, variant: &str) -> Name {
    Name::new(layout, variant, &table().name_chars).unwrap()
}

#[test]
fn x11s_names_read_each_layout_at_its_group() {
    let bytes = b"evdev\0pc105\0us,fr,ara\0,,azerty\0grp:alt_shift_toggle\0";
    let names = from_x11(bytes, table()).unwrap();
    assert_eq!(
        (names.rules.as_str(), names.model.as_str()),
        ("evdev", "pc105")
    );
    assert_eq!(names.options, "grp:alt_shift_toggle");
    let want = [name("us", ""), name("fr", ""), name("ara", "azerty")].map(Some);
    assert_eq!(split(&names, table()), want);
}

#[test]
fn x11s_names_without_a_layout_or_with_odd_characters_give_nothing_there() {
    let t = table();
    assert_eq!(from_x11(b"evdev\0pc105\0\0\0\0", t), None);
    assert_eq!(from_x11(b"", t), None);
    assert_eq!(from_x11(b"evdev\0pc105\0us,F$R\0\0", t), None);
    assert_eq!(from_x11(b"evdev\0pc105\0us\0../x\0\0", t), None);
}

#[test]
fn x11s_odd_rules_model_and_options_never_reach_xkbcommon() {
    let bytes = b"../../tmp/x\0pc/105\0us\0\0grp:alt_shift_toggle,../x:y,lv3:ralt_switch\0";
    let names = from_x11(bytes, table()).unwrap();
    assert_eq!((names.rules.as_str(), names.model.as_str()), ("", ""));
    assert_eq!(names.options, "grp:alt_shift_toggle,lv3:ralt_switch");
}

#[test]
fn gnomes_sources_keep_the_xkb_ones_in_order() {
    let sources = [
        ("xkb", "us"),
        ("ibus", "anthy"),
        ("xkb", "fr+azerty"),
        ("xkb", "ara"),
    ]
    .map(|(k, i)| (k.to_owned(), i.to_owned()));
    let want = [name("us", ""), name("fr", "azerty"), name("ara", "")];
    assert_eq!(from_gnome(&sources, table()), want);
}

#[test]
fn kdes_kxkbrc_lists_its_layouts_only_while_in_use() {
    let text = "[Layout]\nDisplayNames=,,\nLayoutList=us,fr,ara\nUse=true\nVariantList=,,azerty\n\n[Other]\nUse=false\n";
    let want = [name("us", ""), name("fr", ""), name("ara", "azerty")].map(Some);
    assert_eq!(from_kxkbrc(text, table()).unwrap(), want);
    let off = text.replace("Use=true", "Use=false");
    assert_eq!(from_kxkbrc(&off, table()), None);
    assert_eq!(
        from_kxkbrc("[Layout]\nUse=true\nLayoutList=\n", table()),
        None
    );
    assert_eq!(
        from_kxkbrc("[Other]\nUse=true\nLayoutList=us\n", table()),
        None
    );
}

#[test]
fn an_id_is_the_same_at_every_start_and_differs_by_variant() {
    let fr = name("fr", "");
    assert_eq!(fr.id(), name("fr", "").id());
    assert_ne!(fr.id(), name("fr", "azerty").id());
    assert_ne!(
        name("fra", "").id(),
        name("fr", "a").id(),
        "the gap keeps names apart"
    );
}

#[test]
fn a_layout_alone_keeps_the_servers_rules_model_and_options() {
    let server = Rmlvo {
        rules: "evdev".into(),
        model: "pc105".into(),
        layout: "us,fr".into(),
        variant: ",".into(),
        options: "lv3:ralt_switch".into(),
    };
    let alone = name("ara", "azerty").alone(&server);
    assert_eq!(
        (alone.layout.as_str(), alone.variant.as_str()),
        ("ara", "azerty")
    );
    assert_eq!(alone.options, "lv3:ralt_switch");
}

#[test]
fn the_config_folder_is_the_absolute_variable_else_the_homes_fallback() {
    let abs = std::env::temp_dir();
    let c = &table().config;
    let vars = |own: Option<&str>, home: Option<&std::path::Path>| {
        let (own, home) = (own.map(OsString::from), home.map(OsString::from));
        move |n: &str| {
            if n == c.var {
                own.clone()
            } else if n == c.home {
                home.clone()
            } else {
                None
            }
        }
    };
    let own = abs.join("cfg");
    assert_eq!(
        table().config_dir(vars(own.to_str(), Some(&abs))),
        Some(own)
    );
    let home = Some(abs.join(&c.fallback));
    assert_eq!(table().config_dir(vars(Some("relative"), Some(&abs))), home);
    assert_eq!(
        table().config_dir(vars(None, Some(std::path::Path::new("rel")))),
        None
    );
}

#[test]
fn facts_follow_the_table_and_a_variants_own_name() {
    let ar = table().facts(&name("ara", "azerty"));
    assert_eq!((ar.iso.as_str(), ar.native.as_str()), ("ar", "العربية"));
    assert_eq!(ar.layout, "Arabic (AZERTY)");
    assert!(ar.rtl);
    let fr = table().facts(&name("fr", "bepo"));
    assert_eq!(
        (fr.iso.as_str(), fr.layout.as_str(), fr.rtl),
        ("fr", "French", false)
    );
    let de = table().facts(&name("de", ""));
    assert_eq!((de.iso.as_str(), de.layout.as_str()), ("de", "de"));
    assert!(de.native.is_empty() && !de.rtl);
}

#[test]
fn a_variant_in_another_language_and_the_arabic_layouts_read_right() {
    let facts = |l: &str, v: &str| {
        let f = table().facts(&name(l, v));
        (f.iso, f.layout, f.rtl)
    };
    let own = |iso: &str, layout: &str, rtl| (iso.to_owned(), layout.to_owned(), rtl);
    assert_eq!(facts("ca", "eng"), own("en", "English (Canada)", false));
    assert_eq!(
        facts("ca", "fr-legacy"),
        own("fr", "French (Canada, legacy)", false)
    );
    assert_eq!(facts("sy", ""), own("ar", "Arabic (Syria)", true));
    assert_eq!(facts("iq", ""), own("ar", "Arabic (Iraq)", true));
    assert_eq!(
        facts("iq", "ku"),
        own("ku", "Kurdish (Iraq, Latin Q)", false)
    );
    assert_eq!(facts("eg", ""), own("ar", "Arabic (Egypt)", true));
    assert_eq!(facts("dz", "ar"), own("ar", "Arabic (Algeria)", true));
    assert_eq!(
        facts("dz", ""),
        own("kab", "Berber (Algeria, Latin)", false)
    );
    assert_eq!(facts("ma", "french"), own("fr", "French (Morocco)", false));
    assert_eq!(table().facts(&name("dz", "ar")).native, "العربية");
}

/// A small French-like keymap: `a` (alphabetic), `^` dead on its own, `é` with `~` dead on `AltGr`, a two-level `1`,
/// a keypad `*` on every level, Enter, Shift and `AltGr`.
fn french() -> Keymap {
    keymap(vec![
        (24, vec![group(Kind::Alpha, &[sym('a'), sym('A')])]),
        (
            34,
            vec![group(Kind::Four, &[dead(0xfe52, '^'), dead(0xfe57, '¨')])],
        ),
        (
            11,
            vec![group(
                Kind::Four,
                &[sym('é'), sym('2'), dead(0xfe53, '~'), None],
            )],
        ),
        (10, vec![group(Kind::Two, &[sym('&'), sym('1')])]),
        (
            63,
            vec![group(Kind::Four, &[sym('*'), sym('*'), sym('*'), sym('*')])],
        ),
        (36, vec![group(Kind::One, &[sym('\r')])]),
        (50, vec![group(Kind::One, &[bare(0xffe1)])]),
        (108, vec![group(Kind::One, &[bare(0xfe03)])]),
    ])
}

#[test]
fn each_slot_shows_its_level_and_altgr_only_its_own() {
    let a = key_chars(&french(), Some(24), 0);
    assert_eq!(
        (a.base.as_str(), a.shift.as_str(), a.caps.as_str()),
        ("a", "A", "A")
    );
    assert_eq!(
        (a.caps_shift.as_str(), a.altgr.as_str()),
        ("a", ""),
        "AltGr adds no level"
    );
    let one = key_chars(&french(), Some(10), 0);
    assert_eq!(
        (one.base.as_str(), one.shift.as_str(), one.caps.as_str()),
        ("&", "1", "&")
    );
    assert!(one.dead.is_empty());
    let star = key_chars(&french(), Some(63), 0);
    assert_eq!(
        (star.base.as_str(), star.altgr.as_str()),
        ("*", ""),
        "AltGr repeats the base"
    );
}

#[test]
fn a_dead_key_shows_its_own_character_and_is_marked_dead() {
    let hat = key_chars(&french(), Some(34), 0);
    assert_eq!((hat.base.as_str(), hat.shift.as_str()), ("^", "¨"));
    assert!(hat.is_dead(Slot::Base) && hat.is_dead(Slot::Shift));
    let e = key_chars(&french(), Some(11), 0);
    assert_eq!((e.base.as_str(), e.altgr.as_str()), ("é", "~"));
    assert_eq!(e.dead, [Slot::AltGr]);
}

#[test]
fn a_control_a_missing_key_and_a_missing_level_show_empty() {
    assert_eq!(
        key_chars(&french(), Some(36), 0),
        KeyChars::default(),
        "Enter"
    );
    assert_eq!(key_chars(&french(), None, 0), KeyChars::default());
    assert_eq!(key_chars(&french(), Some(99), 0), KeyChars::default());
    let e = key_chars(&french(), Some(11), 0);
    assert_eq!(e.caps, "é", "Caps Lock adds nothing to a four-level key");
}

#[test]
fn a_key_types_anything_with_its_held_modifiers_even_a_control() {
    let keys = &KEYMAP.as_ref().unwrap().keys;
    let map = french();
    assert!(types_any(&map, 36, 0, &[], keys), "Enter types a control");
    assert!(types_any(&map, 34, 0, &[50], keys), "Shift+^ is dead ¨");
    assert!(types_any(&map, 11, 0, &[108], keys), "AltGr+é is dead ~");
    assert!(
        !types_any(&map, 11, 0, &[50, 108], keys),
        "its fourth level is empty"
    );
    assert!(!types_any(&map, 50, 0, &[], keys), "Shift types nothing");
}

#[test]
fn the_layout_in_front_is_the_first_that_types_alike_the_one_at_the_group_first() {
    use super::names::in_front;
    let list = [name("us", ""), name("fr", ""), name("fr", "azerty")];
    let french = |n: &Name| n.layout == "fr";
    assert_eq!(
        in_front(&list, 2, french),
        Some(&list[2]),
        "its own place first"
    );
    assert_eq!(
        in_front(&list, 0, french),
        Some(&list[1]),
        "else the first alike"
    );
    assert_eq!(
        in_front(&list, 9, |n: &Name| n.layout == "us"),
        Some(&list[0])
    );
    assert_eq!(in_front(&list, 0, |_: &Name| false), None);
}
