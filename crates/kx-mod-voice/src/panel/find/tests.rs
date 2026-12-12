//! The find state's aim (ADR-0072): aiming puts the caret at the text's end and holds the layout, letting go gives it
//! back, and the way to a row empties the line too; its print shows no typed text.

use kx_module_api::ports::{LayoutChanged, LayoutId};

use super::Find;
use crate::panel::rig::TYPED;

/// The most the test line holds.
const MOST: usize = 16;

/// A layout of `iso`.
fn front(iso: &str) -> LayoutChanged {
    LayoutChanged {
        id: LayoutId::new(1),
        iso: iso.into(),
        name: iso.into(),
        rtl: false,
    }
}

#[test]
fn aiming_puts_the_caret_at_the_end_and_holds_the_layout_until_let_go() {
    let mut find = Find::default();
    find.write(TYPED, MOST);
    find.line.as_mut().unwrap().place(1);
    assert_eq!((find.before(), find.aimed()), (&TYPED[..1], false));
    find.aim(&front("ar"));
    assert_eq!((find.before(), find.aimed()), (TYPED, true));
    assert!(!format!("{find:?}").contains(TYPED), "never printed");
    assert_eq!(find.release(), Some(front("ar")));
    assert_eq!((find.aimed(), find.release()), (false, None));
}

#[test]
fn the_way_to_a_row_empties_the_line_and_lets_go_of_the_layout() {
    let mut find = Find::default();
    find.aim(&front("ar"));
    assert!(find.let_go(), "it held a layout");
    assert!(!find.aimed() && !find.let_go(), "nothing left");
    find.write(TYPED, MOST);
    assert!(find.let_go(), "it held a letter");
    assert_eq!((find.text(), find.aimed()), ("", false));
}
