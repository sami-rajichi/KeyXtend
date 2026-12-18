//! The Linux shortcut tables, each desktop's list, the plans over small keymaps, the history chord and the home URI.

mod emoji;

use super::plan::{Here, Plan, is_history, plan};
use super::*;
use crate::inject::taps;
use crate::keycodes::KEYCODES;
use crate::keymap::tests::{Kind, bare, group, keymap, sym};
use crate::keymap::{Group, Keymap, Sym};
use kx_module_api::ports::{COPY_ID, COPY_TERM_ID, CUT_ID, PASTE_ID, PASTE_TERM_ID, ShortcutError};

/// The X11 keycodes of left Ctrl, left Shift, left Alt, Super, Insert, C, V, A, Z and Y.
const CTRL: u8 = 37;
const SHIFT: u8 = 50;
const ALT: u8 = 64;
const SUPER: u8 = 133;
const INSERT: u8 = 118;
const KEY_C: u8 = 54;
const KEY_V: u8 = 55;
const KEY_A: u8 = 38;
const KEY_Z: u8 = 52;
const KEY_Y: u8 = 29;

fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

fn id(s: &str) -> ShortcutId {
    ShortcutId::new(s).unwrap()
}

fn ids(desk: Desk) -> Vec<String> {
    table()
        .known(desk, |_| true)
        .into_iter()
        .map(|s| s.id.as_str().to_owned())
        .collect()
}

/// One key, the same in each of two layouts.
fn both(levels: &[Option<Sym>]) -> Vec<Group> {
    vec![group(Kind::One, levels), group(Kind::One, levels)]
}

/// US English then Arabic: Ctrl, Shift, Alt, Super and Insert in both; the letters only in the first, with Arabic ones
/// in the other.
fn us_ara() -> Keymap {
    let latin = |c: char, a: char| vec![group(Kind::Two, &[sym(c)]), group(Kind::Two, &[sym(a)])];
    keymap(vec![
        (CTRL, both(&[bare(0xffe3)])),
        (SHIFT, both(&[bare(0xffe1)])),
        (ALT, both(&[bare(0xffe9)])),
        (SUPER, both(&[bare(0xffeb)])),
        (INSERT, both(&[bare(0xff63)])),
        (KEY_C, latin('c', 'ؤ')),
        (KEY_V, latin('v', 'ر')),
        (KEY_A, latin('a', 'ش')),
        (KEY_Z, latin('z', 'ئ')),
        (KEY_Y, latin('y', 'غ')),
    ])
}

fn here(desk: Desk, map: &Keymap, layout: u32) -> Here<'_> {
    Here {
        desk,
        map,
        layout,
        spare: None,
        terminal: false,
    }
}

#[test]
fn the_tables_parse_and_each_desktop_has_its_own_list() {
    let gnome = ids(Desk::Gnome);
    let kde = ids(Desk::Kde);
    assert!(gnome.contains(&"lock-pc".to_owned()) && kde.contains(&"lock-pc".to_owned()));
    assert!(
        !gnome.contains(&"show-desktop".to_owned()) && kde.contains(&"show-desktop".to_owned())
    );
    for (desk, able, has) in [
        (Desk::Gnome, true, true),
        (Desk::Gnome, false, false),
        (Desk::Kde, false, true),
    ] {
        let known = table().known(desk, |_| able);
        let listed = known.iter().any(|s| s.id == id("task-manager"));
        assert_eq!(listed, has, "{desk:?}, its program installed: {able}");
    }
    assert!(!ids(Desk::Other).contains(&"lock-pc".to_owned()));
    for must in [COPY_ID, PASTE_ID, CUT_ID, COPY_TERM_ID, PASTE_TERM_ID] {
        assert!(gnome.contains(&must.to_owned()), "{must}");
    }
}

#[test]
fn a_table_with_a_twice_listed_id_an_empty_step_or_an_unknown_name_is_refused() {
    let names = "ctrl = 0xffe3\nc = 0x63\n";
    let (_, calls) = SHORTCUTS.split_once("[files]").unwrap();
    let with = |list: &str| format!("bus_timeout_ms = 1\nshortcuts = [{list}]\n[files]{calls}");
    assert!(
        Table::parse(
            &with("{ id = \"copy\", steps = [[\"ctrl\", \"c\"]] }"),
            names
        )
        .is_some()
    );
    let twice = "{ id = \"copy\", steps = [[\"c\"]] }, { id = \"copy\", steps = [[\"c\"]] }";
    assert!(Table::parse(&with(twice), names).is_none());
    let apart = "{ id = \"copy\", steps = [[\"c\"]], on = [\"kde\"] }, { id = \"copy\", any = [[\"c\"]], on = [\"gnome\"] }";
    assert!(
        Table::parse(&with(apart), names).is_some(),
        "one id, two desktops"
    );
    assert!(Table::parse(&with("{ id = \"copy\", steps = [[]] }"), names).is_none());
    assert!(
        Table::parse(&with("{ id = \"copy\", steps = [] }"), names).is_none(),
        "no keys and no call"
    );
    assert!(
        Table::parse(
            &with("{ id = \"copy\", steps = [[\"ctrl\", \"x\"]] }"),
            names
        )
        .is_none()
    );
}

#[test]
fn copy_and_paste_send_a_terminals_own_keys_while_one_is_in_front() {
    let map = us_ara();
    let sent = |what: &str, layout, terminal| {
        let at = Here {
            terminal,
            ..here(Desk::Gnome, &map, layout)
        };
        plan(table(), at, &id(what), &[])
    };
    let (plain, own) = (&[CTRL][..], &[CTRL, SHIFT][..]);
    for (what, key) in [(COPY_ID, KEY_C), (PASTE_ID, KEY_V)] {
        for layout in [0, 1] {
            assert_eq!(sent(what, layout, false), Ok(Plan::Keys(taps(plain, key))));
        }
        assert_eq!(sent(what, 0, true), Ok(Plan::Keys(taps(own, key))));
    }
    let chip = sent(PASTE_TERM_ID, 0, true);
    assert_eq!(chip, Ok(Plan::Keys(taps(own, KEY_V))), "the chip's own ask");
}

#[test]
fn a_layout_without_the_letter_gets_the_chord_gnomes_apps_find() {
    let map = us_ara();
    let both = &[CTRL, SHIFT][..];
    for (what, letter, held, key) in [
        ("redo", KEY_Z, &[CTRL][..], KEY_Y),
        (COPY_TERM_ID, KEY_C, &[CTRL][..], INSERT),
        (PASTE_TERM_ID, KEY_V, both, INSERT),
    ] {
        let sent = |desk, layout| plan(table(), here(desk, &map, layout), &id(what), &[]);
        let usual = Ok(Plan::Keys(taps(both, letter)));
        assert_eq!(sent(Desk::Gnome, 0), usual, "{what} in English");
        assert_eq!(sent(Desk::Kde, 1), usual, "{what} on KDE");
        let found = Ok(Plan::Keys(taps(held, key)));
        assert_eq!(sent(Desk::Gnome, 1), found, "{what} in Arabic");
    }
}

#[test]
fn a_table_whose_foreign_chord_names_no_key_is_refused() {
    let missing = SHORTCUTS.replace(
        "keys = [\"ctrl\", \"insert\"]",
        "keys = [\"ctrl\", \"nokey\"]",
    );
    assert_ne!(missing, SHORTCUTS);
    assert!(Table::parse(&missing, KEYNAMES).is_none());
}

#[test]
fn a_table_whose_terminal_sends_a_shortcut_it_lacks_is_refused() {
    let missing = SHORTCUTS.replace("paste = \"paste-term\"", "paste = \"paste-there\"");
    assert_ne!(missing, SHORTCUTS);
    assert!(Table::parse(&missing, KEYNAMES).is_none());
}

#[test]
fn the_file_manager_shortcut_is_a_call_with_no_keys_to_show() {
    let map = us_ara();
    let files = table()
        .known(Desk::Gnome, |_| true)
        .into_iter()
        .find(|s| s.id == id("file-explorer"))
        .unwrap();
    assert!(files.steps.is_empty());
    assert_eq!(
        plan(
            table(),
            here(Desk::Gnome, &map, 0),
            &id("file-explorer"),
            &[]
        ),
        Ok(Plan::Call(Call::Files))
    );
}

#[test]
fn a_shortcut_presses_its_keys_with_the_latched_ones_once_each() {
    let map = us_ara();
    let at = here(Desk::Gnome, &map, 0);
    assert_eq!(
        plan(table(), at, &id("copy"), &[]),
        Ok(Plan::Keys(taps(&[CTRL], KEY_C)))
    );
    let both = plan(table(), at, &id("copy-term"), &[SHIFT, CTRL]);
    assert_eq!(
        both,
        Ok(Plan::Keys(taps(&[SHIFT, CTRL], KEY_C))),
        "a latched key is pressed once"
    );
    let all = [taps(&[SHIFT, CTRL], KEY_A), taps(&[SHIFT, CTRL], KEY_C)].concat();
    assert_eq!(
        plan(table(), at, &id("copy-all"), &[SHIFT]),
        Ok(Plan::Keys(all)),
        "the latch around each step"
    );
}

#[test]
fn a_key_no_layout_has_refuses_before_anything_goes() {
    let map = us_ara();
    let save = plan(table(), here(Desk::Gnome, &map, 0), &id("save"), &[]);
    assert_eq!(
        save,
        Err(ShortcutError::Refused { sent: 0, total: 4 }),
        "this keymap has no S"
    );
}

#[test]
fn on_arabic_a_shortcut_presses_the_key_of_the_first_layout_that_has_its_letter() {
    let map = us_ara();
    let plan = plan(table(), here(Desk::Kde, &map, 1), &id("paste"), &[]);
    assert_eq!(plan, Ok(Plan::Keys(taps(&[CTRL], KEY_V))));
}

#[test]
fn an_id_the_desktop_lacks_is_unknown() {
    let map = us_ara();
    let lock = plan(table(), here(Desk::Other, &map, 0), &id("lock-pc"), &[]);
    assert_eq!(lock, Err(ShortcutError::Unknown));
    assert_eq!(
        plan(table(), here(Desk::Gnome, &map, 0), &id("no-such"), &[]),
        Err(ShortcutError::Unknown)
    );
}

#[test]
fn kde_alone_has_the_history_chord_read_in_any_order() {
    let map = us_ara();
    let codes = KEYCODES.as_ref().unwrap();
    let scan = |c: u8| codes.scan(c).unwrap();
    let (win, v) = (scan(SUPER), scan(KEY_V));
    assert!(is_history(
        table(),
        here(Desk::Kde, &map, 1),
        codes,
        &[win],
        v
    ));
    assert!(!is_history(
        table(),
        here(Desk::Kde, &map, 0),
        codes,
        &[win, scan(CTRL)],
        v
    ));
    assert!(
        !is_history(table(), here(Desk::Gnome, &map, 0), codes, &[win], v),
        "GNOME's Super+V is its own"
    );
    assert_eq!(table().history_keys(Desk::Gnome), None);
    assert!(table().history_keys(Desk::Kde).is_some());
}
