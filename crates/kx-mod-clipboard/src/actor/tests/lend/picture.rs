//! A picture kept as its PNG alone comes back whole after Paste at once (ADR-0073): the lend asks the media worker for
//! its DIB with the paste, which never waits for it, and puts back PNG and DIB after the gap, as after a late start or
//! a failed write, even one the watch tells. A refused, too big or late DIB, or a new ask in time or an Insert during
//! the wait, puts the PNG back alone, and a late or stray answer is dropped.

use std::time::Duration;

use kx_module_api::ports::{ClipAct, ClipError, ClipNote, ClipPart, PictureError};
use kx_module_api::{Clock, Redacted};
use toml::Value;

use super::super::super::Msg;
use super::super::dib::{dib_part, made};
use super::super::logs::lines_of;
use super::super::rig::Rig;
use super::{SAID, ask, holding, lend, lent, round_trip, said};
use crate::fixture::{MB, image, text};
use crate::media::Made;

/// The put-back of a picture with the DIB the worker made.
fn whole() -> Vec<ClipPart> {
    vec![image(), dib_part(made())]
}

/// Lends with the worker held, so its DIB waits; the paste goes out at once.
fn lend_held(rig: &mut Rig) {
    rig.hold_draws(true);
    lend(rig);
    assert_eq!(rig.pastes().len(), 1, "the paste never waits for the DIB");
    assert_eq!(rig.fakes.writer.writes(), [vec![text(SAID)]]);
}

/// The time from the lend's DIB ask to its end, `media_ms`.
fn media(rig: &Rig) -> Duration {
    rig.settings.media_wait()
}

#[test]
fn a_png_alone_comes_back_with_the_workers_dib() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    assert_eq!(round_trip(&mut rig), whole());
    assert_eq!((lent(&rig), rig.fakes.pics.dib_asks()), (vec![true], 1));
}

#[test]
fn the_paste_goes_out_before_the_dib_which_the_put_back_waits_for() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    rig.answer(true);
    assert_eq!(lent(&rig), [true], "answered before the DIB");
    rig.advance(rig.settings.paste_gap());
    assert_eq!(rig.fakes.writer.writes().len(), 1, "the put-back waits");
    rig.hold_draws(false);
    assert_eq!(rig.fakes.writer.writes().pop(), Some(whole()));
}

#[test]
fn a_refused_or_too_big_dib_puts_the_png_back_alone_with_one_line() {
    let past = vec![0; usize::try_from(MB).unwrap() + 1];
    for answer in [Err(PictureError::Refused), Ok(past)] {
        let mut rig = Rig::build(|_, host| host.put("max_entry_mb", Value::Integer(1)));
        rig.copy(vec![image()], None);
        rig.fakes.pics.queue_dib(answer);
        let mut back = Vec::new();
        let lines = lines_of(|| back = round_trip(&mut rig));
        assert_eq!(back, [image()]);
        let alone = lines.iter().filter(|l| l.contains("PNG alone")).count();
        assert_eq!(alone, 1, "{lines:?}");
    }
}

#[test]
fn a_late_dib_puts_the_png_back_alone_after_media_ms_and_is_dropped() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    rig.answer(true);
    let left = media(&rig).saturating_sub(Duration::from_micros(1));
    rig.advance(left);
    assert_eq!(rig.fakes.writer.writes().len(), 1, "within media_ms");
    assert!(
        rig.wait() <= Duration::from_micros(1),
        "the loop wakes for it"
    );
    rig.advance(Duration::from_micros(1));
    assert_eq!(rig.fakes.writer.writes().pop(), Some(vec![image()]));
    rig.hold_draws(false);
    assert_eq!(
        rig.fakes.writer.writes().len(),
        2,
        "the late DIB is dropped"
    );
}

#[test]
fn a_png_put_back_alone_logs_why_its_dib_wait_ended_by_kind() {
    type End = fn(&mut Rig);
    let ends: [(End, &str); 3] = [
        (|rig| rig.advance(media(rig)), "took too long"),
        (lend, "came first"),
        (Rig::stop, "stopped"),
    ];
    for (end, why) in ends {
        let mut rig = holding(vec![image()]);
        rig.fakes.pics.queue_dib(Ok(made()));
        lend_held(&mut rig);
        rig.answer(true);
        rig.advance(rig.settings.paste_gap());
        let lines = lines_of(|| end(&mut rig));
        let alone: Vec<_> = lines.iter().filter(|l| l.contains("PNG alone")).collect();
        assert!(
            matches!(&alone[..], [l] if l.contains(why)),
            "{why}: {lines:?}"
        );
    }
}

#[test]
fn a_paste_never_answered_still_waits_for_the_dib() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    rig.advance(rig.settings.paste_wait());
    assert_eq!(lent(&rig), [false], "answered no at once");
    assert_eq!(rig.fakes.writer.writes().len(), 1, "the put-back waits");
    rig.hold_draws(false);
    assert_eq!(rig.fakes.writer.writes().pop(), Some(whole()));
}

#[test]
fn a_stray_dib_answer_is_dropped() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    let stray = Made {
        n: u32::MAX,
        dib: Ok(Redacted::new(vec![9; 4])),
    };
    rig.send(Msg::Made(stray));
    rig.answer(true);
    rig.advance(rig.settings.paste_gap());
    assert_eq!(
        rig.fakes.writer.writes().len(),
        1,
        "still waits for its own"
    );
    rig.hold_draws(false);
    assert_eq!(rig.fakes.writer.writes().pop(), Some(whole()));
}

#[test]
fn a_picture_deleted_while_its_dib_is_made_leaves_the_clipboard_empty() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    rig.open();
    rig.send(Msg::Act(ClipAct::DeleteAll));
    rig.send(Msg::Act(ClipAct::Confirm(true)));
    rig.answer(true);
    rig.advance(rig.settings.paste_gap());
    assert_eq!(rig.fakes.writer.writes().pop(), Some(vec![]), "emptied");
    rig.hold_draws(false);
    assert_eq!(rig.fakes.writer.writes().len(), 2, "the DIB is dropped");
}

#[test]
fn a_new_ask_during_the_dib_wait_puts_the_png_back_alone_and_pastes() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    rig.answer(true);
    rig.advance(rig.settings.paste_gap());
    lend(&mut rig);
    assert_eq!(rig.pastes().len(), 2, "the new ask pastes");
    let first = vec![image()];
    assert_eq!(rig.fakes.writer.writes()[1..], [first, vec![text(SAID)]]);
    rig.answer(true);
    rig.advance(rig.settings.paste_gap());
    rig.hold_draws(false);
    assert_eq!(lent(&rig), [true, true]);
    let writes = rig.fakes.writer.writes();
    assert_eq!(writes.len(), 4, "the first DIB is dropped");
    assert_eq!(writes.last(), Some(&whole()), "the picture is back");
}

#[test]
fn a_failed_write_puts_a_png_alone_back_with_its_dib() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    rig.fakes.writer.queue(Err(ClipError::Io));
    lend(&mut rig);
    assert_eq!(lent(&rig), [false]);
    assert_eq!(rig.fakes.writer.writes(), [whole()]);
}

#[test]
fn a_late_start_puts_a_png_alone_back_with_its_dib() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    let start = Duration::from_millis(said().start_ms().into());
    let past = start.saturating_add(Duration::from_millis(1));
    rig.fakes.writer.slow(&rig.fakes.clock, past);
    lend(&mut rig);
    assert_eq!(lent(&rig), [false]);
    assert_eq!(rig.fakes.writer.writes(), [vec![text(SAID)], whole()]);
}

#[test]
fn a_failed_write_whose_note_comes_during_the_wait_still_puts_the_picture_back() {
    for cleared in [false, true] {
        let mut rig = holding(vec![image()]);
        rig.fakes.pics.queue_dib(Ok(made()));
        rig.hold_draws(true);
        rig.fakes.writer.queue(Err(ClipError::Io));
        lend(&mut rig);
        if cleared {
            rig.push(ClipNote::Cleared { app: None });
        } else {
            rig.fakes.clip.echo(&rig.fakes.writer);
            rig.pump();
        }
        rig.hold_draws(false);
        assert_eq!(rig.fakes.writer.writes(), [whole()], "back, {cleared}");
        rig.fakes.clip.echo(&rig.fakes.writer);
        rig.pump();
        lend(&mut rig);
        assert_eq!(rig.pastes().len(), 1, "the next lend pastes, {cleared}");
    }
}

#[test]
fn an_ask_past_its_start_during_the_wait_leaves_the_wait_alone() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    let at = rig.fakes.clock.now();
    lend_held(&mut rig);
    rig.answer(true);
    let start = Duration::from_millis(said().start_ms().into());
    rig.advance(start.saturating_add(Duration::from_millis(1)));
    ask(&mut rig, at);
    assert_eq!(lent(&rig), [true, false]);
    assert_eq!(rig.fakes.writer.writes().len(), 1, "the wait goes on");
    rig.hold_draws(false);
    assert_eq!(rig.fakes.writer.writes().pop(), Some(whole()));
}

#[test]
fn an_insert_during_the_dib_wait_puts_the_png_back_alone_and_goes_on() {
    let mut rig = holding(vec![image()]);
    rig.fakes.pics.queue_dib(Ok(made()));
    lend_held(&mut rig);
    rig.answer(true);
    rig.advance(rig.settings.paste_gap());
    rig.open();
    rig.tick_row(0);
    rig.send(Msg::Act(ClipAct::Insert));
    let first = rig.fakes.writer.writes().get(1).cloned();
    assert_eq!(first, Some(vec![image()]), "the PNG goes back alone first");
    rig.hold_draws(false);
    assert_eq!(rig.pastes().len(), 2, "the insert pastes");
    assert_eq!(rig.fakes.writer.writes().last(), Some(&whole()));
}
