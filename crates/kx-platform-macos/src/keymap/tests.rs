//! Small layouts in the shape macOS gives them: labels, text and shortcuts read from the same keys.

use super::*;

/// Virtual key codes of A, Q, E, C, Space, Return and the key right of P, by place.
pub(crate) const A: Code = 0x00;
pub(crate) const Q: Code = 0x0C;
pub(crate) const E: Code = 0x0E;
pub(crate) const C: Code = 0x08;
pub(crate) const SPACE: Code = 0x31;
pub(crate) const RETURN: Code = 0x24;
pub(crate) const BRACKET: Code = 0x21;

/// Each key of a test layout: its code, and what it types plain, with Shift, with Option and with Command; `^` is dead.
type Row = (Code, [&'static str; 4]);

/// The layout `rows` describe; Caps Lock types as Shift does, on letters alone.
pub(crate) fn keymap(rows: &[Row]) -> Keymap {
    let codes: Vec<Code> = rows.iter().map(|r| r.0).collect();
    Keymap::new(&codes, |code, mix| {
        let [plain, shift, option, command] = rows.iter().find(|r| r.0 == code)?.1;
        let letter = plain.chars().all(char::is_alphabetic);
        let text = match mix {
            Mix::Plain | Mix::CapsShift if letter => plain,
            Mix::Shift | Mix::CapsShift => shift,
            Mix::Caps if letter => shift,
            Mix::Plain | Mix::Caps => plain,
            Mix::Option => option,
            Mix::ShiftOption => "",
            Mix::Command => command,
        };
        let dead = text == "^";
        (!text.is_empty()).then(|| Typed {
            text: text.to_owned(),
            dead,
        })
    })
}

/// French on an Apple keyboard, in part.
pub(crate) fn french() -> Keymap {
    keymap(&[
        (Q, ["a", "A", "æ", "a"]),
        (A, ["q", "Q", "‡", "q"]),
        (E, ["e", "E", "ê", "e"]),
        (C, ["c", "C", "©", "c"]),
        (BRACKET, ["^", "¨", "ô", "^"]),
        (SPACE, [" ", " ", "\u{a0}", " "]),
        (RETURN, ["\r", "\r", "\r", "\r"]),
    ])
}

/// Arabic, in part: with Command it types Latin letters.
pub(crate) fn arabic() -> Keymap {
    keymap(&[
        (A, ["ش", "ِ", "", "a"]),
        (C, ["ؤ", "}", "", "c"]),
        (SPACE, [" ", " ", "", " "]),
        (RETURN, ["\r", "\r", "\r", "\r"]),
    ])
}

#[test]
fn a_key_shows_its_characters_and_its_dead_accent() {
    let map = french();
    let a = map.chars(Q);
    assert_eq!(
        (a.base.as_str(), a.shift.as_str(), a.altgr.as_str()),
        ("a", "A", "æ")
    );
    assert_eq!((a.caps.as_str(), a.caps_shift.as_str()), ("A", "a"));
    assert!(a.dead.is_empty());
    let accent = map.chars(BRACKET);
    assert_eq!(accent.base, "^");
    assert!(accent.is_dead(Slot::Base) && !accent.is_dead(Slot::Shift));
}

#[test]
fn a_key_that_types_a_space_or_a_control_shows_nothing_but_types() {
    let map = french();
    for code in [SPACE, RETURN] {
        assert_eq!(map.chars(code), KeyChars::default(), "{code:#x}");
        assert!(map.types_any(code, &[]));
    }
    assert!(!map.types_any(0x7F, &[]), "a key the layout lacks");
    assert!(map.types_any(A, &[Kind::Control]), "as Command does");
}

#[test]
fn a_character_takes_the_fewest_keys_then_a_dead_key_and_space() {
    let map = french();
    assert_eq!(map.press('a', SPACE), Some(vec![(Q, Mix::Plain)]));
    assert_eq!(map.press('A', SPACE), Some(vec![(Q, Mix::Shift)]));
    assert_eq!(map.press('ê', SPACE), Some(vec![(E, Mix::Option)]));
    let hat = vec![(BRACKET, Mix::Plain), (SPACE, Mix::Plain)];
    assert_eq!(map.press('^', SPACE), Some(hat));
    assert_eq!(map.press('ش', SPACE), None);
}

#[test]
fn a_shortcut_finds_its_letter_by_what_command_types() {
    assert_eq!(french().shortcut('a'), Some(Q), "AZERTY's own place");
    assert_eq!(arabic().shortcut('a'), Some(A), "Latin under Command");
    assert_eq!(arabic().shortcut('z'), None);
}

#[test]
fn held_modifiers_make_one_mix() {
    let want = [
        (vec![], Mix::Plain),
        (vec![Kind::Shift], Mix::Shift),
        (vec![Kind::Option, Kind::Shift], Mix::ShiftOption),
        (vec![Kind::Control], Mix::Command),
        (vec![Kind::Command, Kind::Shift], Mix::Command),
    ];
    for (held, mix) in want {
        assert_eq!(Mix::of(&held), mix, "{held:?}");
    }
}

#[test]
fn typed_text_never_prints() {
    let shown = format!("{:?}", french());
    assert!(!shown.contains('æ'), "{shown}");
}
