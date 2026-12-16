//! The macOS shortcut table and its plans over small layouts.

use super::*;
use crate::keymap::tests::{A, C, Q, arabic, french};
use kx_module_api::ports::{COPY_ID, COPY_TERM_ID, CUT_ID, PASTE_ID, PASTE_TERM_ID};

/// The left Command, Shift and Delete (backward) keys.
const COMMAND: Code = 0x37;
const SHIFT: Code = 0x38;
const BACKSPACE: Code = 0x33;

fn table() -> &'static Table {
    TABLE.as_ref().unwrap()
}

fn id(text: &str) -> ShortcutId {
    ShortcutId::new(text).unwrap()
}

#[test]
fn the_table_has_every_shortcut_the_keyboard_sends_itself() {
    let all = table().known(|_| true);
    for must in [COPY_ID, PASTE_ID, CUT_ID, COPY_TERM_ID, PASTE_TERM_ID] {
        assert!(all.iter().any(|s| s.id == id(must)), "{must}");
    }
    let fewer = table().known(|c| c == Call::Files);
    assert_eq!(all.len() - fewer.len(), 1, "no Activity Monitor, no button");
}

#[test]
fn a_letter_is_the_key_that_types_it_in_the_layout() {
    let copy = |map: &Keymap| table().plan(map, &id("copy"), &[]);
    assert_eq!(copy(&french()), Ok(Plan::Keys(taps(&[COMMAND], C))));
    assert_eq!(copy(&arabic()), Ok(Plan::Keys(taps(&[COMMAND], C))));
    let all = |map: &Keymap| table().plan(map, &id("select-all"), &[]);
    assert_eq!(
        all(&french()),
        Ok(Plan::Keys(taps(&[COMMAND], Q))),
        "AZERTY"
    );
    assert_eq!(all(&arabic()), Ok(Plan::Keys(taps(&[COMMAND], A))));
}

#[test]
fn each_step_goes_whole_and_a_latched_key_is_pressed_once() {
    let plan = table().plan(&french(), &id("delete-all"), &[]);
    let want = [taps(&[COMMAND], Q), taps(&[], BACKSPACE)].concat();
    assert_eq!(plan, Ok(Plan::Keys(want)));
    let latched = table().plan(&french(), &id("copy"), &[COMMAND, SHIFT]);
    assert_eq!(latched, Ok(Plan::Keys(taps(&[COMMAND, SHIFT], C))));
}

#[test]
fn a_call_opens_a_place_and_an_odd_id_or_letter_sends_nothing() {
    let plan = |text: &str| table().plan(&arabic(), &id(text), &[]);
    assert_eq!(plan("file-explorer"), Ok(Plan::Call(Call::Files)));
    assert_eq!(plan("task-manager"), Ok(Plan::Call(Call::Monitor)));
    assert_eq!(plan("no-such"), Err(ShortcutError::Unknown));
    assert_eq!(
        plan("undo"),
        Err(ShortcutError::Failed),
        "a part layout without Z"
    );
}

#[test]
fn a_table_with_an_id_twice_an_empty_step_or_an_unknown_key_is_refused() {
    let with = |list: &str| {
        format!(
            "shortcuts = [{list}]\n[places]\nhome = \"H\"\nmonitor = \"/m\"\n[keys]\nc = \"c\"\n"
        )
    };
    let reads = |list: &str| Table::parse(&with(list)).is_some();
    assert!(reads("{ id = \"copy\", steps = [[\"c\"]] }"));
    assert!(!reads(
        "{ id = \"copy\", steps = [[\"c\"]] }, { id = \"copy\", steps = [[\"c\"]] }"
    ));
    for bad in [
        "steps = [[]]",
        "steps = [[\"d\"]]",
        "steps = []",
        "steps = [[\"c\"]], call = \"files\"",
    ] {
        assert!(!reads(&format!("{{ id = \"copy\", {bad} }}")), "{bad}");
    }
}
