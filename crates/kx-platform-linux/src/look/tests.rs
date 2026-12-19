use super::*;
use std::collections::HashMap;

fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped look table reads")
}

/// The look after `heard`, each a key and what the portal said.
fn after(heard: &[(&str, Said)]) -> SysLook {
    let t = table();
    let mut prefs = Prefs::default();
    for (key, said) in heard {
        prefs.hear(t, key, *said);
    }
    prefs.look(t)
}

#[test]
fn the_shipped_table_reads() {
    let t = table();
    assert_eq!(t.portal.namespace, "org.freedesktop.appearance");
    assert!(t.wait().as_millis() > 0);
}

#[test]
fn nothing_heard_is_the_default_look() {
    assert_eq!(after(&[]), SysLook::default());
}

#[test]
fn prefer_dark_alone_turns_dark_on() {
    let k = &table().keys;
    assert!(after(&[(&k.scheme, Said::Number(1))]).dark);
    for other in [0, 2, 3, u32::MAX] {
        assert!(!after(&[(&k.scheme, Said::Number(other))]).dark, "{other}");
    }
    assert!(
        !after(&[(&k.scheme, Said::Other)]).dark,
        "a wrong type means no preference"
    );
}

#[test]
fn a_later_value_replaces_an_earlier_one() {
    let k = &table().keys;
    let back = after(&[(&k.scheme, Said::Number(1)), (&k.scheme, Said::Number(0))]);
    assert!(!back.dark);
}

#[test]
fn an_accent_in_range_fills_both_modes_opaque() {
    let k = &table().keys;
    let look = after(&[(&k.accent, Said::Colour([0.2, 0.5, 1.0]))]);
    let want = [51, 128, 255, u8::MAX];
    assert_eq!(
        look.accent,
        Some(Accent {
            on_light: want,
            on_dark: want
        })
    );
}

#[test]
fn an_accent_out_of_range_or_of_another_type_is_none() {
    let k = &table().keys;
    for odd in [[1.1, 0.0, 0.0], [0.0, -0.1, 0.0], [0.0, 0.0, f64::NAN]] {
        assert_eq!(
            after(&[(&k.accent, Said::Colour(odd))]).accent,
            None,
            "{odd:?}"
        );
    }
    let unset = after(&[
        (&k.accent, Said::Colour([0.1; 3])),
        (&k.accent, Said::Other),
    ]);
    assert_eq!(unset.accent, None, "a wrong type unsets it");
}

#[test]
fn reduced_motion_turns_animations_off() {
    let k = &table().keys;
    assert!(after(&[(&k.motion, Said::Number(1))]).anim_off);
    assert!(!after(&[(&k.motion, Said::Number(0))]).anim_off);
}

#[test]
fn contrast_and_the_pointer_stay_at_their_defaults() {
    let k = &table().keys;
    let look = after(&[(&k.scheme, Said::Number(1)), (&k.motion, Said::Number(1))]);
    assert_eq!(look.contrast, None);
    assert_eq!(look.pointer_px, SysLook::POINTER_PX);
}

#[test]
fn an_unknown_key_is_not_heard() {
    let t = table();
    let mut prefs = Prefs::default();
    assert!(!prefs.hear(t, "contrast", Said::Number(1)));
    assert!(!prefs.hear(t, "button-placement", Said::Other));
    assert!(prefs.hear(t, &t.keys.scheme, Said::Number(1)));
    assert_eq!(
        prefs,
        Prefs {
            scheme: 1,
            ..Prefs::default()
        }
    );
}

/// The display language from `vars`, as the environment would give them.
fn lang(vars: &[(&str, &str)]) -> String {
    let set: HashMap<&str, &str> = vars.iter().copied().collect();
    language(table(), |name| set.get(name).map(OsString::from))
}

#[test]
fn a_locale_becomes_a_bcp_47_tag() {
    assert_eq!(lang(&[("LANG", "fr_FR.UTF-8")]), "fr-FR");
    assert_eq!(lang(&[("LANG", "ar_TN.UTF-8@latin")]), "ar-TN");
    assert_eq!(lang(&[("LANG", "en")]), "en");
    assert_eq!(lang(&[("LANG", "de_DE@euro")]), "de-DE");
}

#[test]
fn gettext_s_order_picks_the_variable() {
    let all = [
        ("LANG", "en_US.UTF-8"),
        ("LC_MESSAGES", "ar_EG.UTF-8"),
        ("LC_ALL", "fr_CA.UTF-8"),
    ];
    assert_eq!(lang(&all), "fr-CA");
    assert_eq!(lang(&all[..2]), "ar-EG");
    assert_eq!(
        lang(&[("LANGUAGE", "fr_FR:en"), all[0]]),
        "fr-FR",
        "LANGUAGE's first"
    );
}

#[test]
fn the_c_locale_an_empty_or_odd_value_is_skipped() {
    assert_eq!(
        lang(&[("LC_ALL", "C.UTF-8"), ("LANG", "fr_FR.UTF-8")]),
        "fr-FR"
    );
    assert_eq!(lang(&[("LANGUAGE", ""), ("LANG", "POSIX")]), "");
    assert_eq!(lang(&[("LANG", "fr FR")]), "", "a space is no tag");
    assert_eq!(lang(&[]), "");
}
