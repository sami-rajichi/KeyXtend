use super::facts::Facts;
use super::*;
use kx_module_api::ports::{FieldKind, SelKind};
use kx_platform::field::kind;

/// GTK's and Firefox's own roles and states, seen on GNOME 50.
const TEXT_BOX: u32 = 61;
const ENTRY: u32 = 79;
const PASSWORD: u32 = 40;
const TERMINAL: u32 = 60;
const SECTION: u32 = 85;
const PAGE: u32 = 95;
const EDITABLE: u32 = 7;
const FOCUSED: u32 = 12;
const LINES: u32 = 17;
const READ_ONLY: u32 = 43;

fn table() -> &'static Table {
    TABLE
        .as_ref()
        .expect("the shipped accessibility table reads")
}

/// The kind of an element of `role` with the states `on`, that shows no marks.
fn told(role: u32, on: &[u32]) -> FieldKind {
    let facts = Facts {
        role: Some(role),
        states: Some(on.iter().fold(0, |all, bit| all | 1 << bit)),
    };
    kind(facts.boxed(table()), || false)
}

#[test]
fn an_editable_box_with_the_focus_is_text_whatever_its_role() {
    for role in [TEXT_BOX, ENTRY, SECTION] {
        assert_eq!(told(role, &[EDITABLE, FOCUSED]), FieldKind::Text, "{role}");
    }
}

#[test]
fn a_password_box_is_told_by_its_role_alone() {
    assert_eq!(told(PASSWORD, &[EDITABLE, FOCUSED]), FieldKind::Password);
    assert_eq!(told(PASSWORD, &[]), FieldKind::Password);
}

#[test]
fn a_terminal_and_a_read_only_box_are_never_read() {
    assert_eq!(told(TERMINAL, &[EDITABLE, FOCUSED]), FieldKind::Unknown);
    assert_eq!(told(TEXT_BOX, &[FOCUSED]), FieldKind::Unknown);
    let both = [EDITABLE, READ_ONLY, FOCUSED];
    assert_eq!(told(ENTRY, &both), FieldKind::Unknown);
}

#[test]
fn a_page_and_a_box_that_lost_the_focus_are_no_box() {
    assert_eq!(told(PAGE, &[FOCUSED]), FieldKind::None);
    assert_eq!(told(ENTRY, &[EDITABLE]), FieldKind::None);
}

#[test]
fn an_app_that_tells_half_leaves_the_box_unknown() {
    let t = table();
    let half = [
        Facts {
            role: Some(ENTRY),
            states: None,
        },
        Facts {
            role: None,
            states: Some(1 << EDITABLE | 1 << FOCUSED),
        },
        Facts::default(),
    ];
    for facts in half {
        assert_eq!(kind(facts.boxed(t), || false), FieldKind::Unknown);
        assert!(!facts.told(), "so the look at it is a miss");
    }
}

#[test]
fn only_one_mark_over_and_over_hides_a_text() {
    let h = &table().hidden;
    for shown in ["•", "••••••", "●●●", "***"] {
        assert!(h.hides(shown), "{shown}");
    }
    for shown in ["", "•a", "a•", "*•", "hello", "  "] {
        assert!(!h.hides(shown), "{shown}");
    }
    assert!(h.look > 1);
}

#[test]
fn only_a_box_of_one_line_may_hide_its_text() {
    let facts = |states| Facts { role: None, states };
    assert!(facts(Some(1 << EDITABLE)).one_line(table()));
    assert!(!facts(Some(1 << LINES)).one_line(table()));
    assert!(facts(None).one_line(table()), "an app that does not tell");
}

#[test]
fn an_element_holds_the_focus_only_when_its_app_tells_so() {
    let facts = |states| Facts { role: None, states };
    assert!(facts(Some(1 << FOCUSED | 1 << EDITABLE)).focused(table()));
    assert!(!facts(Some(1 << EDITABLE)).focused(table()));
    assert!(!facts(None).focused(table()), "an app that does not tell");
}

#[test]
fn the_wait_to_join_is_set() {
    assert!(!table().join().is_zero());
}

/// The chips' kind of an element of `role` with the states `on`, that hides its text or not.
fn chips(role: u32, on: &[u32], hides: bool) -> SelKind {
    let facts = Facts {
        role: Some(role),
        states: Some(on.iter().fold(0, |all, bit| all | 1 << bit)),
    };
    facts.chips(table(), || hides)
}

#[test]
fn the_chips_see_an_editable_box_whatever_its_role_and_focus() {
    for role in [TEXT_BOX, ENTRY, SECTION] {
        assert_eq!(chips(role, &[EDITABLE], false), SelKind::Editable, "{role}");
        assert_eq!(chips(role, &[EDITABLE, FOCUSED], false), SelKind::Editable);
    }
}

#[test]
fn the_chips_see_a_page_and_a_read_only_box_as_read_only() {
    assert_eq!(chips(PAGE, &[FOCUSED], false), SelKind::ReadOnly);
    assert_eq!(chips(SECTION, &[], false), SelKind::ReadOnly);
    assert_eq!(
        chips(ENTRY, &[EDITABLE, READ_ONLY], false),
        SelKind::ReadOnly
    );
}

#[test]
fn the_chips_see_a_terminal_by_its_role() {
    assert_eq!(
        chips(TERMINAL, &[EDITABLE, FOCUSED], false),
        SelKind::Terminal
    );
    assert_eq!(chips(TERMINAL, &[], false), SelKind::Terminal);
}

#[test]
fn a_password_box_and_one_line_of_marks_close_the_chips() {
    assert_eq!(chips(PASSWORD, &[EDITABLE], false), SelKind::Closed);
    assert_eq!(chips(ENTRY, &[EDITABLE], true), SelKind::Closed);
    let lines = chips(TEXT_BOX, &[EDITABLE, LINES], true);
    assert_eq!(
        lines,
        SelKind::Editable,
        "a box of many lines hides nothing"
    );
}

#[test]
fn an_app_that_tells_half_closes_the_chips() {
    let half = [
        Facts {
            role: Some(ENTRY),
            states: None,
        },
        Facts {
            role: None,
            states: Some(1 << EDITABLE),
        },
    ];
    for facts in half {
        assert_eq!(facts.chips(table(), || false), SelKind::Closed);
    }
}

#[test]
fn boxes_are_asked_from_the_screen_or_the_window() {
    let c = &table().coords;
    assert_ne!(c.of(Origin::Screen), c.of(Origin::Window));
}
