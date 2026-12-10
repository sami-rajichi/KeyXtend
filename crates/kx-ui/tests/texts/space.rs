//! The space bar's pieces (ADR-0022, edge case 14): the language, the joiner `lang.space` holds between its variables
//! and the layout, cleaned as the filled text is, in a row that reads the keyboard text's way.

use crate::{CONTROLS, all, items, lang};
use kx_ui::i18n::{SpacePiece, SpaceView};

/// The OS's names on an Arabic layout: the language's own name and the layout's, which is Latin.
const ARABIC: [&str; 2] = ["العربية", "Arabic (102) AZERTY"];

/// Piece `text`, in the Arabic font when `ar`.
fn piece(text: &str, ar: bool) -> SpacePiece {
    SpacePiece {
        text: text.to_owned(),
        ar,
    }
}

#[test]
fn the_space_bar_gives_the_language_the_joiner_and_the_layout_in_the_texts_direction() {
    let en = lang("en").space_view(&items(&["English", "US"]));
    let pieces = vec![
        piece("English", false),
        piece(" · ", false),
        piece("US", false),
    ];
    assert_eq!(en, SpaceView { rtl: false, pieces });
    for (tag, rtl) in [("en", false), ("fr", false), ("ar", true)] {
        let view = lang(tag).space_view(&items(&ARABIC));
        assert_eq!(view.rtl, rtl, "{tag}");
        let fonts: Vec<bool> = view.pieces.iter().map(|p| p.ar).collect();
        assert_eq!(
            fonts,
            [true, false, false],
            "{tag}: only the Arabic name takes the Arabic font"
        );
    }
}

#[test]
fn the_pieces_read_as_the_filled_text_readers_hear_in_every_language() {
    let parts = [
        items(&ARABIC),
        items(&["français", "French (Legacy, AZERTY)"]),
        items(&["English"]),
        items(&["a", "b", "c"]),
        Vec::new(),
    ];
    for t in all() {
        for p in &parts {
            let joined: String = t
                .space_view(p)
                .pieces
                .iter()
                .map(|x| x.text.as_str())
                .collect();
            assert_eq!(joined, t.space(p), "{}: {p:?}", t.lang().tag);
        }
    }
}

#[test]
fn os_names_lose_their_hidden_marks_and_a_part_of_marks_alone_is_left_out() {
    let marks: String = CONTROLS.iter().collect();
    let en = lang("en");
    let marked = [format!("{marks}English{marks}"), format!("{marks}US")];
    assert_eq!(
        en.space_view(&marked),
        en.space_view(&items(&["English", "US"]))
    );
    let lone = en.space_view(&[marks.clone(), "US".to_owned()]);
    assert_eq!(lone.pieces, [piece("US", false)], "one part stands alone");
    assert!(en.space_view(&[marks]).pieces.is_empty());
}
