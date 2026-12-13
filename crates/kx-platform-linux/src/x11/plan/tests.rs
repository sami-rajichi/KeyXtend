use super::*;
use proptest::prelude::*;

/// Atoms as a test names them: "above", skip-taskbar, skip-pager, sticky, `WM_TAKE_FOCUS` and two others.
const ABOVE: u32 = 301;
const TASKBAR: u32 = 302;
const PAGER: u32 = 303;
const STICKY: u32 = 304;
const TAKE_FOCUS: u32 = 400;
const DELETE: u32 = 401;
const PING: u32 = 402;
/// The input hint's flag, and the window-group flag Qt sets.
const INPUT: u32 = 1;
const GROUP: u32 = 64;

/// The marks the shipped table gives, over the test's atoms.
fn marks() -> Marks {
    let table = crate::x11::table::TABLE.as_ref().unwrap();
    Marks {
        states: vec![ABOVE, TASKBAR, PAGER, STICKY],
        take_focus: TAKE_FOCUS,
        hints_len: table.icccm.hints_len,
        input_flag: table.icccm.input_flag,
        add: table.ewmh.add,
        source: table.ewmh.source,
    }
}

/// What a Qt window with `Qt.Tool | Qt.WindowDoesNotAcceptFocus` holds before the guard: a group hint, input false
/// (Qt's `updateDoesNotAcceptFocus`), `WM_TAKE_FOCUS` (always added by Qt's `create`) and "above" from its flags.
fn qt_window() -> Holds {
    Holds {
        hints: vec![GROUP | INPUT, 0, 0, 0, 0, 0, 0, 0, 77],
        protocols: vec![DELETE, TAKE_FOCUS, PING],
        states: vec![ABOVE],
    }
}

#[test]
fn the_table_gives_the_spec_numbers() {
    let m = marks();
    assert_eq!(
        (m.add, m.source),
        (1, 2),
        "add; a pager's or the user's own request"
    );
    assert_eq!((m.hints_len, m.input_flag), (9, 1), "ICCCM WM_HINTS");
}

#[test]
fn a_mapped_qt_window_loses_take_focus_and_asks_for_the_missing_states() {
    let steps = plan(&qt_window(), Route::Manager, &marks());
    assert_eq!(
        steps,
        [
            Step::Protocols(vec![DELETE, PING]),
            Step::Ask([1, TASKBAR, PAGER, 2, 0]),
            Step::Ask([1, STICKY, 0, 2, 0]),
        ],
        "its hints already refuse input; above is already on"
    );
}

#[test]
fn with_no_window_manager_the_guard_writes_the_states_itself() {
    let steps = plan(&qt_window(), Route::Direct, &marks());
    assert_eq!(
        steps,
        [
            Step::Protocols(vec![DELETE, PING]),
            Step::States(vec![ABOVE, TASKBAR, PAGER, STICKY]),
        ]
    );
}

#[test]
fn a_bare_window_gets_every_step_and_four_states_take_two_messages() {
    let steps = plan(&Holds::default(), Route::Manager, &marks());
    assert_eq!(
        steps,
        [
            Step::Hints(vec![INPUT, 0, 0, 0, 0, 0, 0, 0, 0]),
            Step::Ask([1, ABOVE, TASKBAR, 2, 0]),
            Step::Ask([1, PAGER, STICKY, 2, 0]),
        ]
    );
}

#[test]
fn a_guarded_window_needs_nothing_more() {
    let guarded = Holds {
        hints: vec![GROUP | INPUT, 0],
        protocols: vec![DELETE, PING],
        states: vec![PAGER, STICKY, ABOVE, TASKBAR],
    };
    for route in [Route::Manager, Route::Direct] {
        assert!(plan(&guarded, route, &marks()).is_empty(), "{route:?}");
    }
}

#[test]
fn hints_that_take_input_are_turned_off_and_the_rest_kept() {
    let m = marks();
    let takes = vec![GROUP | INPUT, 1, 3, 0, 0, 0, 0, 0, 77];
    assert_eq!(
        plan(
            &Holds {
                hints: takes,
                ..qt_window()
            },
            Route::Manager,
            &m
        )[0],
        Step::Hints(vec![GROUP | INPUT, 0, 3, 0, 0, 0, 0, 0, 77])
    );
    let unflagged = vec![GROUP, 0];
    assert_eq!(no_input(&unflagged, 9, INPUT)[..2], [GROUP | INPUT, 0]);
    assert!(
        takes_input(&unflagged, INPUT),
        "an input field without its flag says nothing"
    );
    assert!(takes_input(&[INPUT], INPUT), "a short WM_HINTS");
}

#[test]
fn only_a_present_take_focus_changes_the_protocols() {
    assert_eq!(without(&[DELETE, PING], TAKE_FOCUS), None);
    assert_eq!(without(&[TAKE_FOCUS], TAKE_FOCUS), Some(vec![]));
}

#[test]
fn restack_and_activate_carry_the_source_first() {
    assert_eq!(restack(2, 9, 0), [2, 9, 0, 0, 0]);
    assert_eq!(activate(2, 0, 5), [2, 0, 5, 0, 0]);
}

proptest! {
    #[test]
    fn after_the_plan_the_window_is_guarded(
        hints in prop::collection::vec(any::<u32>(), 0..12),
        protocols in prop::collection::vec(prop_oneof![Just(TAKE_FOCUS), Just(DELETE), Just(PING)], 0..4),
        states in prop::collection::vec(prop_oneof![Just(ABOVE), Just(TASKBAR), Just(PAGER), Just(STICKY), Just(9u32)], 0..5),
    ) {
        let m = marks();
        let mut now = Holds { hints, protocols, states };
        for step in plan(&now, Route::Direct, &m) {
            match step {
                Step::Hints(h) => now.hints = h,
                Step::Protocols(p) => now.protocols = p,
                Step::States(s) => now.states = s,
                Step::Ask(_) => prop_assert!(false, "no message without a window manager"),
            }
        }
        prop_assert!(plan(&now, Route::Direct, &m).is_empty());
        prop_assert!(!takes_input(&now.hints, INPUT));
        prop_assert!(!now.protocols.contains(&TAKE_FOCUS));
    }
}
