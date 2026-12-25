//! The shared read rules over a scripted reader: reads and looks come from the focused box, our own focus reads
//! nothing, a late read never starts, and the cut at the read cap and the deadline.

use super::script::{Desk, El, other, own, silent};
use super::*;
use crate::deadline;
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldEnds, FieldKind};
use std::sync::mpsc;
use std::time::Duration;

/// A text box of another app.
fn theirs() -> El {
    other(FieldKind::Text, 1)
}

/// A minute from now, which no test reaches.
fn far() -> Instant {
    deadline(Duration::from_secs(60))
}

/// What `serve` answers to two words before the caret, read by `by`.
fn before(desk: &Desk, by: Instant) -> Result<Option<(FieldKind, String)>, FieldError> {
    let (reply, answer) = mpsc::channel();
    let max_words = 2;
    serve(
        desk,
        Job(Ask::Before {
            max_words,
            by,
            reply,
        }),
    );
    let read = answer.recv().unwrap()?;
    Ok(read.map(|r| (r.kind, r.text.map_or_default(Redacted::into_inner))))
}

/// What `serve` answers to whether the text ends with `ap`, read by `by`.
fn ends(desk: &Desk, by: Instant) -> Result<Option<FieldEnds>, FieldError> {
    let (reply, answer) = mpsc::channel();
    let text = Redacted::new(String::from("ap"));
    serve(desk, Job(Ask::Ends { text, by, reply }));
    answer.recv().unwrap()
}

/// What `serve` answers to a look at the focused box, by `by`.
fn look(desk: &Desk, by: Instant) -> Result<Option<FieldChange>, FieldError> {
    let (reply, answer) = mpsc::channel();
    serve(desk, Job(Ask::Look { by, reply }));
    answer.recv().unwrap()
}

#[test]
fn a_look_names_the_focused_box_and_reads_no_text() {
    let desk = Desk::on(Ok(theirs()));
    assert_eq!(look(&desk, far()), Ok(theirs().1));
    assert_eq!((desk.looks(), desk.reads()), (1, 0));
}

#[test]
fn a_read_comes_back_from_the_focused_box() {
    let desk = Desk::on(Ok(theirs()));
    assert_eq!(
        before(&desk, far()),
        Ok(Some((FieldKind::Text, "2 words".to_owned())))
    );
    let ended = FieldEnds::new(FieldKind::Text, Some(true));
    assert_eq!(
        ends(&desk, far()),
        Ok(Some(ended)),
        "with the kind the check saw"
    );
    assert_eq!(desk.reads(), 2);
}

#[test]
fn focus_in_our_own_process_reads_as_none_and_reads_nothing() {
    let desk = Desk::on(Ok(own(FieldKind::Text, 1)));
    assert_eq!(before(&desk, far()), Ok(None));
    assert_eq!(ends(&desk, far()), Ok(None));
    assert_eq!(look(&desk, far()), Ok(None));
    assert_eq!(desk.reads(), 0);
}

#[test]
fn a_late_read_times_out_before_it_looks_at_the_focus() {
    let desk = Desk::on(Ok(theirs()));
    let past = Instant::now()
        .checked_sub(Duration::from_millis(1))
        .unwrap();
    assert_eq!(before(&desk, past), Err(FieldError::TimedOut));
    assert_eq!(ends(&desk, past), Err(FieldError::TimedOut));
    assert_eq!(look(&desk, past), Err(FieldError::TimedOut));
    assert_eq!((desk.looks(), desk.reads()), (0, 0));
}

#[test]
fn a_refused_focus_lookup_passes_its_error_on() {
    let desk = Desk::on(Err(FieldError::Refused));
    assert_eq!(before(&desk, far()), Err(FieldError::Refused));
    assert_eq!(look(&desk, far()), Err(FieldError::Refused));
    assert_eq!(desk.reads(), 0);
}

#[test]
fn a_look_at_an_element_that_does_not_say_what_it_is_is_refused() {
    let desk = Desk::on(Ok(silent()));
    assert_eq!(look(&desk, far()), Err(FieldError::Refused));
}

#[test]
fn the_deadline_is_later_and_never_overflows() {
    assert_eq!(late(far()), Ok(()));
    assert!(deadline(Duration::MAX) <= Instant::now());
}

#[test]
fn the_cut_at_the_cap_drops_the_first_word_it_may_have_split() {
    assert_eq!(after_first("ord two three"), " two three");
    assert_eq!(
        after_first(" two three"),
        " two three",
        "a cut between words keeps all"
    );
    assert_eq!(after_first("word"), "");
    assert_eq!(after_first("لمة كلمتان"), " كلمتان");
}
