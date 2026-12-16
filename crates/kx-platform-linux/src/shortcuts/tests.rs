//! The Linux shortcut tables, each desktop's list, the plans over small keymaps, the history chord and the home URI.

mod emoji;

use super::plan::{Here, Plan, file_uri, is_history, plan};
use super::*;
use crate::inject::taps;
use crate::keycodes::KEYCODES;
use crate::keymap::tests::{Kind, bare, group, keymap, sym};
use crate::keymap::{Group, Keymap, Sym};
use kx_module_api::ports::{COPY_ID, COPY_TERM_ID, CUT_ID, PASTE_ID, PASTE_TERM_ID, ShortcutError};

/// The X11 keycodes of left Ctrl, left Shift, left Alt, Super, C, V and A.
const CTRL: u8 = 37;
const SHIFT: u8 = 50;
const ALT: u8 = 64;
const SUPER: u8 = 133;
const KEY_C: u8 = 54;
const KEY_V: u8 = 55;
const KEY_A: u8 = 38;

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

/// US English then Arabic: Ctrl, Shift, Alt and Super in both; C, V and A only in the first, with Arabic letters there.
fn us_ara() -> Keymap {
    let latin = |c: char, a: char| vec![group(Kind::Two, &[sym(c)]), group(Kind::Two, &[sym(a)])];
    keymap(vec![
        (CTRL, both(&[bare(0xffe3)])),
        (SHIFT, both(&[bare(0xffe1)])),
        (ALT, both(&[bare(0xffe9)])),
        (SUPER, both(&[bare(0xffeb)])),
        (KEY_C, latin('c', 'ؤ')),
        (KEY_V, latin('v', 'ر')),
        (KEY_A, latin('a', 'ش')),
    ])
}

fn here(desk: Desk, map: &Keymap, layout: u32) -> Here<'_> {
    Here {
        desk,
        map,
        layout,
        spare: None,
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

#[test]
fn the_home_folder_goes_as_a_file_uri_with_odd_bytes_escaped() {
    let files = &table().files;
    let uri = file_uri(files, "/home/user one/مجلد".as_bytes()).unwrap();
    assert_eq!(uri, "file:///home/user%20one/%D9%85%D8%AC%D9%84%D8%AF");
    assert_eq!(file_uri(files, b"home/x"), None, "not absolute");
}
