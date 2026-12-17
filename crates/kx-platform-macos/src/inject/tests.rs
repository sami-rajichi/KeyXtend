//! The typing plans on macOS: each event's flags, text cut into events, and text pressed on a layout's own keys.

use super::*;
use crate::keycodes::{KEYCODES, Kind};
use crate::keymap::tests::{A, BRACKET, E, Q, RETURN as ENTER, SPACE as BAR, arabic, french};
use proptest::prelude::*;

/// The left Shift, Option and Command keys.
const SHIFT: Code = 0x38;
const OPTION: Code = 0x3A;
const COMMAND: Code = 0x37;
/// The left arrow.
const LEFT: Code = 0x7B;

fn codes() -> &'static Keycodes {
    KEYCODES.as_ref().unwrap()
}

/// The flags of `ops`' events.
fn flags(ops: Vec<Op>) -> Vec<u64> {
    events(codes(), ops).iter().map(|e| e.flags).collect()
}

/// A text event of `text`.
fn typed(text: &str) -> Op {
    Op::Text(Redacted::new(text.to_owned()))
}

#[test]
fn the_shipped_table_holds_a_whole_character() {
    assert!(TABLE.as_ref().unwrap().units >= 2);
}

#[test]
fn a_chord_goes_down_in_order_and_up_in_reverse_with_its_flags() {
    let ops = taps(&[COMMAND, SHIFT], A);
    let up = [Op::Up(A), Op::Up(SHIFT), Op::Up(COMMAND)];
    assert_eq!(ops[3..], up);
    let side = |k| codes().modifier(k).unwrap().flags();
    let (cmd, both) = (side(COMMAND), side(COMMAND) | side(SHIFT));
    assert_eq!(flags(ops), [cmd, both, both, both, cmd, 0]);
    assert_eq!(flags(taps(&[], A)), [0, 0], "a plain key carries none");
}

#[test]
fn an_arrow_carries_its_own_marks_and_the_next_key_none() {
    let own = codes().marks(LEFT);
    let cmd = codes().modifier(COMMAND).unwrap().flags();
    let ops = [taps(&[COMMAND], LEFT), taps(&[COMMAND], A)].concat();
    let want = [cmd, cmd | own, cmd | own, 0, cmd, cmd, cmd, 0];
    assert_eq!(flags(ops), want);
}

#[test]
fn long_text_is_cut_between_characters_and_a_line_break_is_return() {
    let plan = |text: &str, units| unicode(codes(), &arabic(), text, units);
    assert_eq!(plan("مرحبا", 3), Ok(vec![typed("مرح"), typed("با")]));
    assert_eq!(
        plan("a😀b", 2),
        Ok(vec![typed("a"), typed("😀"), typed("b")])
    );
    let lines = vec![typed("a"), Op::Down(ENTER), Op::Up(ENTER), typed("b")];
    for text in ["a\nb", "a\r\nb", "a\rb"] {
        assert_eq!(plan(text, 20), Ok(lines.clone()), "{text:?}");
    }
    assert_eq!(plan("\u{7}", 20), Err(InjectError::Unmappable), "a bell");
    assert_eq!(plan("", 20), Ok(Vec::new()));
}

#[test]
fn text_by_keys_holds_what_each_character_needs() {
    let plan = |text: &str| keys(codes(), &french(), text);
    assert_eq!(plan("aê"), Ok([taps(&[], Q), taps(&[OPTION], E)].concat()));
    assert_eq!(plan("A"), Ok(taps(&[SHIFT], Q)));
    assert_eq!(plan("^"), Ok([taps(&[], BRACKET), taps(&[], BAR)].concat()));
    assert_eq!(plan("aش"), Err(InjectError::Unmappable), "nothing goes");
}

proptest! {
    #[test]
    fn unicode_events_hold_the_text_in_order_and_never_past_the_limit(
        text in "[a-zé-ùا-ي😀-😎 ]{0,60}",
        units in 2_usize..25,
    ) {
        let ops = unicode(codes(), &french(), &text, units).unwrap();
        let parts: Vec<String> = ops.iter().map(|op| match op {
            Op::Text(t) => t.expose().clone(),
            _ => String::new(),
        }).collect();
        prop_assert!(parts.iter().all(|p| !p.is_empty() && p.encode_utf16().count() <= units));
        prop_assert_eq!(parts.concat(), text);
    }

    #[test]
    fn every_chord_ends_with_no_modifier_held(
        held in proptest::sample::subsequence(Kind::ALL.to_vec(), 0..=4),
        key in 0_u16..0x30,
    ) {
        let held: Vec<Code> = held.into_iter().filter_map(|k| codes().key_of(k)).collect();
        let events = events(codes(), taps(&held, key));
        prop_assert_eq!(events.last().map(|e| e.flags), Some(0));
    }
}
