//! The typed-text events: their names and gates, and `Debug` that never shows a typed or suggested text.

use super::*;
use crate::capability::is_kebab;
use crate::ports::{
    AssistAsk, AssistChanged, AssistNote, AssistToggle, BoardPlace, BoardPlaceAsk, LatchesAsk,
    LatchesChanged, LatchesUsed, LayoutAsk, LayoutChanged, PanelLine, PointerMoved, PointerPressed,
    PointerReleased, PowerAsk, PowerAsked, PowerChanged, ScrollAimed, ScrollAsk, ScrollChanged,
    ScrollPage, ScrollPeek, ScrollStop, ScrollTap,
};
use crate::{ModuleStateChanged, Notice, NoticeAnswered, REDACTED_MARKER, SettingsChanged};
use std::collections::HashSet;

/// Texts that appear nowhere else in the output: a Latin one and an Arabic one ("hello").
const SECRETS: [&str; 2] = ["zebra-quartz", "مرحبا"];
/// The `ReadFocusedText` gate.
const READ: Option<Capability> = Some(Capability::ReadFocusedText);

/// An event's name and gate.
fn row<E: Event>() -> (&'static str, Option<Capability>) {
    (E::NAME, E::CAPABILITY)
}

/// The words events, in the order `events_have_their_names` checks.
fn words() -> [(&'static str, Option<Capability>); 13] {
    [
        row::<Typed>(),
        row::<TypingMode>(),
        row::<TypingModeAsk>(),
        row::<TypeWord>(),
        row::<Suggested>(),
        row::<ChipPicked>(),
        row::<WordsAsk>(),
        row::<AimedLine>(),
        row::<ChipRoom>(),
        row::<ChipRoomAsk>(),
        row::<PressesWanted>(),
        row::<PanelPressesWanted>(),
        row::<PressesAsk>(),
    ]
}

/// Every other event name in the crate.
fn older() -> [&'static str; 28] {
    [
        BoardPlace::NAME,
        BoardPlaceAsk::NAME,
        Notice::NAME,
        NoticeAnswered::NAME,
        ModuleStateChanged::NAME,
        SettingsChanged::NAME,
        LayoutChanged::NAME,
        LayoutAsk::NAME,
        AssistToggle::NAME,
        AssistChanged::NAME,
        AssistAsk::NAME,
        AssistNote::NAME,
        PointerMoved::NAME,
        PointerPressed::NAME,
        PointerReleased::NAME,
        LatchesChanged::NAME,
        LatchesUsed::NAME,
        LatchesAsk::NAME,
        ScrollTap::NAME,
        ScrollStop::NAME,
        ScrollPeek::NAME,
        ScrollChanged::NAME,
        ScrollAsk::NAME,
        ScrollAimed::NAME,
        ScrollPage::NAME,
        PowerAsked::NAME,
        PowerChanged::NAME,
        PowerAsk::NAME,
    ]
}

/// Secret `n` as a redacted text.
fn secret(n: usize) -> Redacted<String> {
    Redacted::new(SECRETS[n].to_owned())
}

/// A lane of a word chip and a saved-email chip, one per secret, with the email list open on both.
fn suggested() -> Suggested {
    let chip = |n, kind| Chip {
        text: secret(n),
        kind,
    };
    let list = ListPage {
        items: vec![chip(0, ChipKind::Email), chip(1, ChipKind::Saved)],
        page: 0,
        pages: 1,
    };
    Suggested {
        round: 7,
        lane: Lane::Chips(vec![chip(0, ChipKind::Word), chip(1, ChipKind::Saved)]),
        forgetting: false,
        learn: true,
        on: true,
        list: Some(list),
    }
}

#[test]
fn events_have_their_names() {
    let want = [
        "typed",
        "typing-mode",
        "typing-mode-ask",
        "type-word",
        "suggested",
        "chip-picked",
        "words-ask",
        "aimed-line",
        "chip-room",
        "chip-room-ask",
        "presses-wanted",
        "panel-presses-wanted",
        "presses-ask",
    ];
    assert_eq!(words().map(|r| r.0), want);
}

#[test]
fn every_event_but_the_press_events_needs_read_focused_text() {
    let want = [
        READ, READ, READ, READ, READ, READ, READ, READ, READ, READ, None, None, None,
    ];
    assert_eq!(
        words().map(|r| r.1),
        want,
        "a press request or ask carries nothing"
    );
}

#[test]
fn names_are_kebab_case_and_unique_in_the_crate() {
    let ours = words().map(|r| r.0);
    assert!(ours.iter().all(|n| is_kebab(n)), "{ours:?}");
    let others: HashSet<_> = older().into_iter().collect();
    let mine: HashSet<_> = ours.iter().copied().collect();
    assert_eq!(mine.len(), ours.len(), "{ours:?}");
    assert!(mine.is_disjoint(&others), "{ours:?}");
}

#[test]
fn debug_never_shows_a_typed_or_suggested_text() {
    let typed = Typed {
        piece: Piece::Text(secret(1)),
    };
    let word = TypeWord {
        round: 7,
        erase: 2,
        text: secret(0),
        line: false,
    };
    let lane = suggested();
    let list = lane.list.clone();
    let aimed = AimedLine {
        line: PanelLine::Search(secret(1)),
    };
    let shown = [
        format!("{typed:?}"),
        format!("{word:?}"),
        format!("{lane:?}"),
        format!("{list:?}"),
        format!("{aimed:?}"),
    ];
    for text in shown {
        assert!(text.contains(REDACTED_MARKER), "{text}");
        for secret in SECRETS {
            assert!(!text.contains(secret), "{text} shows {secret}");
        }
    }
}

#[test]
fn a_saved_email_is_a_chip_kind_of_its_own() {
    let kinds = [
        ChipKind::Word,
        ChipKind::Domain,
        ChipKind::Email,
        ChipKind::Saved,
        ChipKind::More,
        ChipKind::Undo,
    ];
    let unique: HashSet<ChipKind> = kinds.into_iter().collect();
    assert_eq!(unique.len(), kinds.len(), "a saved email is no typed one");
    assert_eq!(format!("{:?}", ChipKind::Saved), "Saved");
}

#[test]
fn erase_counts_characters_not_utf16_units() {
    assert_eq!(TypeWord::erase_of("ap"), Some(2));
    assert_eq!(TypeWord::erase_of(SECRETS[1]), Some(5), "Arabic letters");
    let face = "a\u{1F600}";
    assert_eq!(face.encode_utf16().count(), 3);
    assert_eq!(
        TypeWord::erase_of(face),
        Some(2),
        "one press per surrogate pair"
    );
    assert_eq!(
        TypeWord::erase_of("e\u{301}"),
        Some(2),
        "a combining accent counts"
    );
    let long = "a".repeat(usize::from(u16::MAX) + 1);
    assert_eq!(TypeWord::erase_of(&long), None);
}

#[test]
fn the_list_asks_carry_the_rows_the_ui_shows() {
    let more = WordsAsk::More { rows: 5 };
    let page = WordsAsk::Page { page: -1, rows: 4 };
    assert_eq!(format!("{more:?}"), "More { rows: 5 }");
    assert_eq!(format!("{page:?}"), "Page { page: -1, rows: 4 }");
}

#[test]
fn a_type_word_still_shows_its_round_and_erase() {
    let word = TypeWord {
        round: 7,
        erase: 2,
        text: secret(0),
        line: true,
    };
    let want = format!("TypeWord {{ round: 7, erase: 2, text: {REDACTED_MARKER}, line: true }}");
    assert_eq!(format!("{word:?}"), want);
}

#[test]
fn no_panel_line_is_the_default_and_a_private_line_carries_no_text() {
    assert_eq!(PanelLine::default(), PanelLine::None);
    let private = AimedLine {
        line: PanelLine::Private,
    };
    assert_eq!(format!("{private:?}"), "AimedLine { line: Private }");
}

#[test]
fn a_word_fits_the_cap_when_its_erase_and_its_characters_each_stay_within() {
    assert!(TypeWord::fits(3, "hello ", 6));
    assert!(!TypeWord::fits(7, "hi", 6), "the erase is over");
    assert!(!TypeWord::fits(0, "hello there", 6), "the text is over");
    assert!(
        TypeWord::fits(2, SECRETS[1], 5),
        "Arabic letters count once each"
    );
    assert!(
        TypeWord::fits(0, "\u{1F600}\u{1F600}", 2),
        "a surrogate pair counts once"
    );
}

#[test]
fn a_press_request_names_its_asker() {
    assert_eq!(
        PressAsker::ALL,
        [
            PressAsker::Predict,
            PressAsker::Selection,
            PressAsker::Voice
        ]
    );
    let wanted = PressesWanted {
        asker: PressAsker::Selection,
        on: true,
    };
    assert_eq!(
        format!("{wanted:?}"),
        "PressesWanted { asker: Selection, on: true }"
    );
}

#[test]
fn the_mode_tells_no_cap_until_the_keyboard_does() {
    assert_eq!(TypingMode::default().cap, None);
}

/// Each hidden part adds a chip, up to the top of the chips' range.
#[test]
fn the_lane_room_adds_the_freed_chips_up_to_the_top() {
    assert_eq!(lane_room(5, 0, 7), 5);
    assert_eq!(lane_room(5, 2, 7), 7);
    assert_eq!(lane_room(6, 2, 7), 7, "never past the top");
    assert_eq!(lane_room(3, 1, 7), 4);
    assert_eq!(lane_room(u8::MAX, u8::MAX, 7), 7, "no overflow");
    assert_eq!(
        format!("{:?}", ChipRoom { extra: 2 }),
        "ChipRoom { extra: 2 }"
    );
}
