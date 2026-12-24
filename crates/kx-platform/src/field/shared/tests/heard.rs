//! An element that says it took the focus: only the box the system names is told, as programs behind the front one say it
//! too, such as a browser with no window.

use super::*;

/// What a browser with no window says again and again: its frame took the focus, then its page.
fn behind() -> [super::super::super::script::El; 2] {
    [other(FieldKind::None, 2), other(FieldKind::Unknown, 3)]
}

#[test]
fn programs_behind_that_say_they_took_the_focus_leave_the_box_in_front() {
    let rig = Rig::new();
    let desk = Desk::on(Ok(other(FieldKind::Text, 1)));
    rig.shared.heard(&desk, &other(FieldKind::Text, 1));
    for el in behind().iter().cycle().take(6) {
        rig.shared.heard(&desk, el);
        let kind = rig.shared.kind();
        assert_eq!(kind, FieldKind::Text, "the box in front stays");
    }
    let front = change(FieldKind::Text, 1);
    assert!(rig.heard().iter().all(|c| *c == front), "{:?}", rig.heard());
    let counts = Counts {
        told: 7,
        again: 6,
        unseen: 0,
    };
    assert_eq!(rig.shared.counts(), counts, "the log tells how often");
}

#[test]
fn a_text_box_behind_never_opens_the_password_box_in_front() {
    let rig = Rig::new();
    let desk = Desk::on(Ok(other(FieldKind::Password, 1)));
    rig.shared.heard(&desk, &other(FieldKind::Text, 2));
    assert_eq!(rig.shared.kind(), FieldKind::Password);
    assert_eq!(rig.heard(), [change(FieldKind::Password, 1)]);
}

#[test]
fn a_box_the_system_does_not_name_is_unknown_until_it_does() {
    let rig = Rig::new();
    let front = other(FieldKind::Text, 1);
    let desk = Desk::on(Err(FieldError::TimedOut));
    rig.shared.heard(&desk, &front);
    let kind = rig.shared.kind();
    assert_eq!(kind, FieldKind::Unknown, "the sender alone is no proof");
    desk.put(Ok(front));
    rig.shared.heard(&desk, &front);
    assert_eq!(rig.shared.kind(), FieldKind::Text);
    let told = [FieldChange::UNSEEN, change(FieldKind::Text, 1)];
    assert_eq!(rig.heard(), told);
}

#[test]
fn our_own_element_asks_nothing_and_our_own_focus_keeps_the_last_box() {
    let rig = Rig::new();
    let desk = Desk::on(Ok(other(FieldKind::Text, 1)));
    rig.shared.heard(&desk, &own(FieldKind::Text, 9));
    assert_eq!((desk.looks(), rig.heard().len()), (0, 0));
    rig.shared.heard(&desk, &other(FieldKind::Text, 1));
    desk.put(Ok(own(FieldKind::Text, 9)));
    rig.shared.heard(&desk, &behind()[0]);
    assert_eq!(rig.shared.kind(), FieldKind::Text);
    assert_eq!(rig.heard(), [change(FieldKind::Text, 1)]);
}

#[test]
fn a_system_with_no_one_to_ask_is_told_the_sender_and_our_own_keeps_the_last_box() {
    let rig = Rig::new();
    rig.shared.moved(&Script, &other(FieldKind::Password, 2));
    rig.shared.moved(&Script, &own(FieldKind::Text, 3));
    assert_eq!(rig.heard(), [change(FieldKind::Password, 2)]);
}

#[test]
fn after_the_run_dropped_nobody_is_asked_or_told() {
    let desk = Desk::on(Ok(other(FieldKind::Text, 1)));
    let rig = Rig::told(&desk);
    rig.shared.stop();
    rig.shared.heard(&desk, &other(FieldKind::Password, 2));
    assert_eq!(desk.looks(), 1, "a late event makes no look");
    assert_eq!(rig.heard(), [change(FieldKind::Text, 1)]);
}
