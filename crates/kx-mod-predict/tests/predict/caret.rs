//! The caret's own moves, which a system that tells no press elsewhere tells instead: one no key of ours explains reads
//! the box again once the caret rests, and the echo of our own keys reads nothing.

use crate::line::search;
use crate::rig::{Rig, plant};
use kx_mod_predict::Msg;
use kx_module_api::ports::{FieldKind, Piece};
use std::time::Duration;

/// A rig in English whose learner knows a few words, in a text box that holds `before`.
fn rigged(before: &'static str) -> Rig {
    let mut rig = Rig::build(|f, _| {
        plant(f, "en", &["hello", "help", "world", "wide"]);
        f.field.set_before(Some(before));
    });
    rig.lang("en");
    rig.focus(FieldKind::Text);
    rig
}

/// How long the caret rests before the box is read again.
fn rest(rig: &Rig) -> Duration {
    Duration::from_millis(rig.settings.caret_ms.into())
}

/// The caret moves, and the text before it is now `before`.
fn moves(rig: &mut Rig, before: &str) {
    rig.fakes.field.set_before(Some(before));
    rig.fakes.field.move_caret();
    rig.told();
}

/// Time passes by `by`, then the actor ticks.
fn waits(rig: &mut Rig, by: Duration) {
    rig.advance(by);
    rig.tick();
}

/// How often the box was read.
fn reads(rig: &Rig) -> usize {
    rig.fakes.field.before_calls()
}

#[test]
fn a_caret_moved_by_a_click_shows_the_words_of_its_new_place_once_it_rests() {
    let mut rig = rigged("");
    rig.typed("hel");
    let rest = rest(&rig);
    waits(&mut rig, rest);
    moves(&mut rig, "hello w");
    assert_eq!(rig.wait(), Some(rest), "the thread wakes for it");
    assert!(rig.words().contains(&"hello".to_owned()), "not at once");
    waits(&mut rig, rest);
    let mut words = rig.words();
    words.sort();
    assert_eq!(words, ["wide", "world"]);
}

#[test]
fn the_echo_of_our_own_keys_reads_nothing() {
    let mut rig = rigged("");
    let (before, rest) = (reads(&rig), rest(&rig));
    for key in ["h", "e", "l"] {
        rig.typed(key);
        rig.advance(rest / 2);
        moves(&mut rig, "hel");
    }
    waits(&mut rig, rest);
    assert_eq!(reads(&rig), before);
}

#[test]
fn an_echo_that_comes_before_the_keyboard_tells_its_piece_reads_nothing() {
    let mut rig = rigged("hel");
    let (before, rest) = (reads(&rig), rest(&rig));
    moves(&mut rig, "hello ");
    rig.typed("lo ");
    waits(&mut rig, rest);
    assert_eq!(reads(&rig), before);
}

#[test]
fn an_arrow_reads_the_box_again_once_the_app_moved_its_caret() {
    let mut rig = rigged("hello wi");
    rig.send(Msg::Typed(Piece::Break));
    let before = reads(&rig);
    moves(&mut rig, "hel");
    let rest = rest(&rig);
    waits(&mut rig, rest);
    assert_eq!(reads(&rig), before + 1);
    assert!(rig.words().contains(&"hello".to_owned()));
}

#[test]
fn moves_close_together_read_the_box_once() {
    let mut rig = rigged("");
    let (before, rest) = (reads(&rig), rest(&rig));
    for _ in 0..4 {
        moves(&mut rig, "wi");
        waits(&mut rig, rest / 2);
        assert_eq!(reads(&rig), before, "still moving");
    }
    waits(&mut rig, rest);
    waits(&mut rig, rest);
    assert_eq!(reads(&rig), before + 1);
}

#[test]
fn a_caret_in_a_password_box_or_behind_a_panels_line_reads_nothing() {
    let mut rig = rigged("");
    let rest = rest(&rig);
    rig.focus(FieldKind::Password);
    let before = reads(&rig);
    moves(&mut rig, "hel");
    waits(&mut rig, rest);
    assert_eq!(reads(&rig), before, "a password box");
    rig.focus(FieldKind::Text);
    rig.line(search("wi"));
    let before = reads(&rig);
    moves(&mut rig, "hel");
    waits(&mut rig, rest);
    assert_eq!(reads(&rig), before, "a panel's line");
}
