//! Typing into the find line (ADR-0072): while it is aimed, letters, Space, Backspace, Delete and a chip's word change
//! its text at the caret, Left and Right move the caret, and Enter lets it go; off it the keys reach nothing.

use kx_module_api::Redacted;
use kx_module_api::ports::{PanelKey, PanelLine};

use super::aim::{aim, arabic};
use super::find::{on_page_one, tick_on_page_two};
use super::picks::on_compare;
use super::*;
use crate::settings::FIND_MAX;
use crate::view::find::tests::rig_on;

/// A search that narrows the Models page's list to a few rows.
const WORD: &str = "whisper";
/// "Salam", four Arabic letters of one UTF-16 unit each.
const ARABIC: &str = "سلام";

/// A key from our keyboard, on the view the ui would have drawn now.
fn press(rig: &mut Rig, key: &PanelKey) -> Vec<Do> {
    rig.view();
    rig.with(|p, f| p.line_key(key, f))
}

/// The letters `text` as one key.
fn letters(text: &str) -> PanelKey {
    PanelKey::Text(Redacted::new(text.to_owned()))
}

/// A chip's word: `erase` letters before the caret, then `text`.
fn word(erase: u16, text: &str) -> PanelKey {
    PanelKey::Word {
        erase,
        text: Redacted::new(text.to_owned()),
    }
}

/// Types `text` letter by letter.
fn type_in(rig: &mut Rig, text: &str) {
    for c in text.chars() {
        assert!(press(rig, &letters(&c.to_string())).is_empty());
    }
}

/// The Models page's search line as drawn: its text and caret.
fn line(rig: &mut Rig) -> (String, u32) {
    let view = rig.view().unwrap();
    let find = &models(&view).find;
    (find.text.expose().clone(), *find.caret.expose())
}

/// The line the keyboard hears from the open panel.
fn heard(rig: &mut Rig) -> PanelLine {
    rig.with(|p, f| p.line(f)).unwrap()
}

/// The search line heard with `before` its caret.
fn search(before: &str) -> PanelLine {
    PanelLine::Search(Redacted::new(before.to_owned()))
}

/// Every key the keyboard sends.
fn every_key() -> [PanelKey; 11] {
    [
        letters("w"),
        word(1, "w"),
        PanelKey::Tick,
        PanelKey::Erase,
        PanelKey::Delete,
        PanelKey::Left,
        PanelKey::Right,
        PanelKey::Up,
        PanelKey::Down,
        PanelKey::Enter,
        PanelKey::Esc,
    ]
}

#[test]
fn off_the_aimed_line_the_keys_reach_nothing_on_models_or_compare() {
    for mut rig in [rig_on(&["groq"]), on_compare()] {
        rig.click(&VoiceClick::Row(0));
        let before = rig.view();
        for key in every_key() {
            assert!(press(&mut rig, &key).is_empty(), "{key:?}");
        }
        assert_eq!(rig.view(), before);
        assert_eq!(heard(&mut rig), PanelLine::None);
        let texts = (rig.panel.find.text(), rig.panel.picks.find.text());
        assert_eq!(texts, ("", ""));
    }
}

#[test]
fn letters_typed_while_aimed_reach_the_line_and_narrow_the_list_as_a_written_search_does() {
    let [mut typed, mut written] = [rig_on(&["groq"]), rig_on(&["groq"])];
    let rows = |rig: &mut Rig| {
        rig.click(&VoiceClick::Rows(u8::MAX));
        models(&rig.view().unwrap()).rows.clone()
    };
    let whole = rows(&mut typed).len();
    aim(&mut typed);
    type_in(&mut typed, WORD);
    written.with(|p, f| p.find_write(WORD, f));
    let narrowed = rows(&mut typed);
    assert_eq!(narrowed, rows(&mut written));
    assert!(!narrowed.is_empty() && narrowed.len() < whole, "narrowed");
    let end = u32::try_from(WORD.len()).unwrap();
    assert_eq!(line(&mut typed), (WORD.to_owned(), end));
}

#[test]
fn space_backspace_delete_and_arrows_act_at_the_caret_and_the_keyboard_hears_before_it() {
    let mut rig = rig_on(&[]);
    aim(&mut rig);
    type_in(&mut rig, "abc");
    assert_eq!(heard(&mut rig), search("abc"));
    let steps = [
        (PanelKey::Left, "abc", 2),
        (PanelKey::Left, "abc", 1),
        (PanelKey::Tick, "a bc", 2),
        (PanelKey::Erase, "abc", 1),
        (PanelKey::Delete, "ac", 1),
        (PanelKey::Right, "ac", 2),
        (PanelKey::Right, "ac", 2),
        (PanelKey::Erase, "a", 1),
    ];
    for (key, text, caret) in steps {
        assert!(press(&mut rig, &key).is_empty(), "{key:?}");
        assert_eq!(line(&mut rig), (text.to_owned(), caret), "{key:?}");
        let before = &text[..usize::try_from(caret).unwrap()];
        assert_eq!(heard(&mut rig), search(before), "{key:?}");
    }
}

#[test]
fn in_an_arabic_search_the_arrows_follow_its_right_to_left_reading() {
    let mut rig = rig_on(&[]);
    aim(&mut rig);
    type_in(&mut rig, ARABIC);
    let end = u32::try_from(ARABIC.chars().count()).unwrap();
    press(&mut rig, &PanelKey::Right);
    assert_eq!(line(&mut rig).1, end - 1, "Right goes back");
    press(&mut rig, &PanelKey::Left);
    assert_eq!(line(&mut rig).1, end, "Left goes on");
}

#[test]
fn a_word_replaces_the_letters_before_the_caret_stopping_at_the_lines_start() {
    let mut rig = rig_on(&[]);
    aim(&mut rig);
    type_in(&mut rig, "wisp");
    assert!(press(&mut rig, &word(4, WORD)).is_empty());
    let end = u32::try_from(WORD.len()).unwrap();
    assert_eq!(line(&mut rig), (WORD.to_owned(), end));
    for _ in 0..3 {
        press(&mut rig, &PanelKey::Left);
    }
    press(&mut rig, &word(u16::MAX, "x"));
    assert_eq!(line(&mut rig), ("xper".to_owned(), 1));
    assert_eq!(heard(&mut rig), search("x"));
}

#[test]
fn each_text_change_goes_to_page_one_and_clears_the_models_tick_and_other_keys_keep_them() {
    let mut rig = rig_on(&["groq"]);
    aim(&mut rig);
    tick_on_page_two(&mut rig);
    // A search for "a" keeps a second page to tick on.
    let keys = [
        (letters("a"), true),
        (word(1, "a"), false),
        (PanelKey::Tick, true),
        (PanelKey::Erase, true),
        (word(0, " "), true),
        (word(1, ""), true),
        (PanelKey::Tick, true),
        (PanelKey::Left, false),
        (PanelKey::Delete, true),
        (PanelKey::Right, false),
        (PanelKey::Up, false),
        (PanelKey::Down, false),
        (PanelKey::Esc, false),
    ];
    for (key, change) in keys {
        press(&mut rig, &key);
        if change {
            assert!(on_page_one(&rig), "{key:?}");
            tick_on_page_two(&mut rig);
        } else {
            let kept = (rig.panel.at, rig.panel.ticks.len());
            assert_eq!(kept, (1, 1), "{key:?}");
        }
    }
    assert_eq!(line(&mut rig), ("a".to_owned(), 1));
}

#[test]
fn on_compare_a_text_change_goes_to_page_one_and_keeps_the_ticks() {
    let mut rig = on_compare();
    rig.click(&VoiceClick::Rows(1));
    rig.click(&VoiceClick::Row(0));
    let ticks = rig.panel.ticks.clone();
    let next = VoiceClick::Page { back: false };
    aim(&mut rig);
    for key in [letters("a"), PanelKey::Erase] {
        rig.click(&next);
        assert_eq!(rig.panel.at, 1, "{key:?}: on page two");
        press(&mut rig, &key);
        rig.view();
        assert_eq!((&rig.panel.ticks, rig.panel.at), (&ticks, 0), "{key:?}");
    }
}

#[test]
fn enter_lets_the_line_go_with_its_held_language_and_esc_up_and_down_keep_it() {
    let mut rig = rig_on(&["groq"]);
    let english = rig.front.clone();
    rig.front = arabic();
    aim(&mut rig);
    rig.front = english;
    type_in(&mut rig, "a");
    for key in [PanelKey::Esc, PanelKey::Up, PanelKey::Down] {
        assert!(press(&mut rig, &key).is_empty(), "{key:?}");
        assert_eq!(heard(&mut rig), search("a"), "{key:?}");
    }
    assert_eq!(rig.view().unwrap().lang.iso, "ar", "held");
    assert!(press(&mut rig, &PanelKey::Enter).is_empty());
    let view = rig.view().unwrap();
    let left = (view.lang.iso.as_str(), models(&view).find.aimed);
    assert_eq!(left, ("en", false));
    assert_eq!(heard(&mut rig), PanelLine::None);
    press(&mut rig, &letters("b"));
    assert_eq!(line(&mut rig).0, "a", "no longer aimed");
    let mut compare = on_compare();
    aim(&mut compare);
    press(&mut compare, &PanelKey::Enter);
    assert!(!compare.panel.picks.find.aimed(), "Compare's lets go too");
}

#[test]
fn the_line_stops_at_find_max_as_every_typed_line_does() {
    let mut rig = rig_on(&[]);
    rig.settings.find_max = *FIND_MAX.start();
    let max = usize::from(rig.settings.find_max);
    aim(&mut rig);
    press(&mut rig, &letters(&"a".repeat(max * 2)));
    let full = "a".repeat(max + 1);
    assert_eq!(line(&mut rig).0, full, "one past, then no more");
    press(&mut rig, &PanelKey::Tick);
    press(&mut rig, &word(0, "b"));
    assert_eq!(line(&mut rig).0, full);
}

#[test]
fn the_panels_and_the_find_states_prints_show_no_typed_text_and_no_caret() {
    let mut rig = rig_on(&[]);
    aim(&mut rig);
    type_in(&mut rig, TYPED);
    rig.view();
    let prints = |rig: &Rig| [format!("{:?}", rig.panel), format!("{:?}", rig.panel.find)];
    let at_end = prints(&rig);
    rig.with(|p, f| p.line_key(&PanelKey::Left, f));
    let back = &TYPED[..TYPED.len() - 1];
    assert_eq!(heard(&mut rig), search(back), "the caret moved");
    assert_eq!(prints(&rig), at_end, "the caret never prints");
    for shown in at_end {
        assert!(!shown.contains(TYPED), "{shown}");
    }
}
