//! A look the fake's system does not answer, held to the port: told as an unknown box, never over a password box, and
//! made good by the watch itself or at a nudge.

use super::*;

/// The box `fake` has in front, of `kind`.
fn front(fake: &FakeFieldWatch, kind: FieldKind) -> FieldChange {
    let box_id = fake.box_id();
    FieldChange { kind, box_id }
}

/// What a watch heard, without the thread.
fn told(heard: &Heard) -> Vec<FieldChange> {
    heard.lock().unwrap().iter().map(|h| h.0).collect()
}

#[test]
fn a_miss_is_told_as_an_unknown_box_that_a_look_still_finds() {
    let fake = FakeFieldWatch::new();
    let (mut run, heard) = watched(&fake);
    fake.set_before(Some(TEXT));
    fake.focus(FieldKind::Text);
    fake.miss();
    let text = front(&fake, FieldKind::Text);
    assert_eq!(told(&heard), [text, FieldChange::UNSEEN]);
    assert_eq!(run.kind(), FieldKind::Unknown);
    assert_eq!(read(run.as_mut(), 2), Ok(None), "never read meanwhile");
    assert_eq!(run.look(), Ok(Some(text)));
}

#[test]
fn a_nudge_or_the_watch_itself_tells_the_box_again_once() {
    let fake = FakeFieldWatch::new();
    let (mut run, heard) = watched(&fake);
    fake.focus(FieldKind::Text);
    run.nudge();
    fake.find();
    assert_eq!(told(&heard).len(), 1, "a named box is told no more");
    for nudged in [true, false] {
        fake.miss();
        if nudged {
            run.nudge();
        } else {
            fake.find();
        }
        assert_eq!(run.kind(), FieldKind::Text);
    }
    let (text, none) = (front(&fake, FieldKind::Text), FieldChange::UNSEEN);
    assert_eq!(told(&heard), [text, none, text, none, text]);
    assert_eq!(fake.nudges(), 2);
}

#[test]
fn a_miss_leaves_a_password_box_one() {
    let fake = FakeFieldWatch::new();
    let (run, heard) = watched(&fake);
    fake.focus(FieldKind::Password);
    fake.miss();
    assert_eq!(run.kind(), FieldKind::Password);
    assert_eq!(told(&heard).len(), 1);
}
