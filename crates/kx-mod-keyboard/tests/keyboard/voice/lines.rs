//! The Voice panel's lines from the keyboard's side (ADR-0049, ADR-0072): one panel shows at a time, the keys go to
//! the voice module only while its page shows a key line or the find line's search and it is aimed at, and Esc always
//! reaches the app. Prediction hears a private line, so its lane stays empty, and reads a search as the clipboard's,
//! whose picked word reaches the search as one key.

use crate::assist::{Bench, ear};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    AimedLine, ClipAct, ClipPanel, FaceAction, FillClose, FillPanel, PanelKey, PanelLine, Piece,
    PointerPressed, Scan, TextRoute, TypeWord, Typed, VoiceClose, VoiceLine, VoiceLineKey,
};
use kx_platform_fake::Stroke;
use std::sync::{Arc, Mutex, PoisonError};

/// The board's Q key.
const LETTER: &str = "c-0x0010";
/// The board's Esc key, as it reaches the app.
const ESC: u16 = 0x01;
/// The window in front while the tests aim.
const WINDOW: u64 = 1;
/// Another window.
const ELSEWHERE: u64 = 2;

/// What the other modules heard from the keyboard, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Said {
    /// A key for the Voice panel's line.
    Key(PanelKey),
    /// The Voice panel was asked to close.
    Close,
    /// Quick-fill was asked to close.
    FillClose,
    /// The clipboard panel was asked to close.
    ClipClose,
    /// The line prediction follows.
    Line(PanelLine),
    /// A piece told to prediction.
    Piece(Piece),
}

/// The keyboard on a bus the test listens to.
struct Lines {
    b: Bench,
    said: Arc<Mutex<Vec<Said>>>,
}

impl Lines {
    /// The keyboard started, with what it said at start already taken.
    fn new() -> Self {
        let said = Arc::default();
        let s = Arc::clone(&said);
        let b = Bench::after(None, move |bus| {
            vec![
                ear(bus, &s, |e: &VoiceLineKey| Said::Key(e.0.clone())),
                ear(bus, &s, |_: &VoiceClose| Said::Close),
                ear(bus, &s, |_: &FillClose| Said::FillClose),
                ear(bus, &s, |_: &ClipAct| Said::ClipClose),
                ear(bus, &s, |e: &AimedLine| Said::Line(e.line.clone())),
                ear(bus, &s, |e: &Typed| Said::Piece(e.piece.clone())),
            ]
        });
        b.rig.fakes.injector.set_window(Some(WINDOW));
        let l = Self { b, said };
        l.said();
        l
    }

    /// The keyboard with the Voice panel open on a key page, with what that said already taken.
    fn on_key_page() -> Self {
        Self::on(PanelLine::Private)
    }

    /// The keyboard with the Voice panel open on `line`, with what that said already taken.
    fn on(line: PanelLine) -> Self {
        let l = Self::new();
        l.line(Some(line));
        l.said();
        l.strokes();
        l
    }

    /// The voice module says which line its panel shows.
    fn line(&self, line: Option<PanelLine>) {
        self.b.send(&VoiceLine(line));
    }

    /// What the keyboard said since the last look.
    fn said(&self) -> Vec<Said> {
        std::mem::take(&mut *self.said.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// What reached the app since the last look.
    fn strokes(&self) -> Vec<Stroke> {
        let injector = &self.b.rig.fakes.injector;
        let strokes = injector.strokes();
        injector.clear();
        strokes
    }

    /// Clicks the letter: true when the voice line took it, false when the app did.
    fn letter_to_line(&self) -> bool {
        self.b.rig.tap(LETTER).unwrap();
        let keys: Vec<_> = (self.said().into_iter())
            .filter(|s| matches!(s, Said::Key(_) | Said::Piece(_)))
            .collect();
        match (keys.as_slice(), self.strokes().as_slice()) {
            ([Said::Key(key)], []) if *key == PanelKey::Text(Redacted::new("q".into())) => true,
            ([Said::Piece(_)], [stroke]) if *stroke == q() => false,
            other => panic!("the letter went nowhere or twice: {other:?}"),
        }
    }
}

/// The find line's search holding `text`, as the voice module tells it.
fn search(text: &str) -> PanelLine {
    PanelLine::Search(Redacted::new(text.into()))
}

/// The letter as it reaches the app.
fn q() -> Stroke {
    Stroke::Text(Redacted::new("q".into()), TextRoute::Unicode)
}

#[test]
fn the_voice_panel_opening_closes_the_other_two_and_either_of_them_closes_it() {
    let l = Lines::new();
    l.line(Some(PanelLine::None));
    assert_eq!(l.said(), [Said::FillClose, Said::ClipClose]);
    l.b.send(&ClipPanel { open: true });
    assert_eq!(l.said(), [Said::FillClose, Said::Close]);
    l.b.send(&FillPanel { open: true });
    assert_eq!(l.said(), [Said::ClipClose, Said::Close]);
}

#[test]
fn letters_go_to_the_key_line_and_prediction_hears_a_private_line() {
    let l = Lines::new();
    l.line(Some(PanelLine::Private));
    assert!(l.said().contains(&Said::Line(PanelLine::Private)));
    assert!(l.letter_to_line());
    l.b.rig.tap("enter").unwrap();
    assert_eq!(l.said(), [Said::Key(PanelKey::Enter)]);
    assert!(l.strokes().is_empty());
}

#[test]
fn with_no_line_on_its_page_every_key_reaches_the_app() {
    let l = Lines::on_key_page();
    l.line(Some(PanelLine::None));
    assert!(l.said().contains(&Said::Line(PanelLine::None)));
    assert!(!l.letter_to_line());
    l.b.rig.tap("enter").unwrap();
    assert_eq!(l.strokes().len(), 1);
}

#[test]
fn esc_reaches_the_app_while_the_line_is_aimed() {
    for line in [PanelLine::Private, search("a")] {
        let l = Lines::on(line.clone());
        l.b.rig.tap("esc").unwrap();
        assert_eq!(l.strokes(), [Stroke::Tap(Scan::new(ESC))], "{line:?}");
        assert!(!l.said().iter().any(|s| matches!(s, Said::Key(_))));
        assert!(l.letter_to_line(), "{line:?}: the line keeps its aim");
    }
}

#[test]
fn on_the_find_lines_search_the_keys_go_to_it_unlearned_and_prediction_reads_it() {
    let l = Lines::new();
    l.line(Some(search("")));
    assert!(l.said().contains(&Said::Line(search(""))));
    assert!(l.letter_to_line(), "a letter, and no piece");
    let keys = [
        ("space", PanelKey::Tick),
        ("bksp", PanelKey::Erase),
        ("del", PanelKey::Delete),
        ("left", PanelKey::Left),
        ("right", PanelKey::Right),
        ("enter", PanelKey::Enter),
    ];
    for (id, key) in keys {
        l.b.rig.tap(id).unwrap();
        assert_eq!(l.said(), [Said::Key(key)], "{id}");
    }
    assert!(l.strokes().is_empty());
}

#[test]
fn a_word_picked_for_the_search_reaches_the_voice_module_as_one_key_and_nothing_reaches_the_app() {
    let l = Lines::on(search("co"));
    let text = || Redacted::new("cohere ".to_owned());
    let pick = TypeWord {
        round: 0,
        erase: 2,
        text: text(),
        line: true,
    };
    l.b.send(&pick);
    let word = PanelKey::Word {
        erase: 2,
        text: text(),
    };
    assert_eq!(l.said(), [Said::Key(word)], "one key, and no piece learned");
    assert!(l.strokes().is_empty(), "nothing reaches the app");
}

#[test]
fn once_the_search_lets_go_every_key_reaches_the_app() {
    let l = Lines::on(search("a"));
    l.line(Some(PanelLine::None));
    l.said();
    let keys = [
        LETTER, "space", "bksp", "del", "left", "right", "up", "down", "enter", "esc",
    ];
    for id in keys {
        l.b.rig.tap(id).unwrap();
        assert_eq!(l.strokes().len(), 1, "{id}");
    }
    assert!(!l.said().iter().any(|s| matches!(s, Said::Key(_))));
}

#[test]
fn a_window_taking_the_front_takes_the_searchs_keys_as_the_clipboards() {
    let l = Lines::on(search("a"));
    l.b.rig.fakes.injector.set_window(Some(ELSEWHERE));
    assert!(!l.letter_to_line(), "a search follows the window in front");
}

#[test]
fn an_outside_click_takes_the_aim_and_a_press_on_the_panel_brings_it_back() {
    let l = Lines::on_key_page();
    l.b.send(&PointerPressed { ours: false });
    assert!(!l.letter_to_line());
    l.b.rig.act(FaceAction::AimPanel).unwrap();
    assert!(l.letter_to_line());
}

#[test]
fn a_window_taking_the_front_never_takes_the_keys_letters() {
    let l = Lines::on_key_page();
    l.b.rig.fakes.injector.set_window(Some(ELSEWHERE));
    assert!(l.letter_to_line(), "a key's letters stay in its line");
}

#[test]
fn the_panel_closing_or_a_restart_gives_the_keys_back() {
    let mut l = Lines::on_key_page();
    l.line(None);
    assert!(!l.letter_to_line());
    l.line(Some(PanelLine::Private));
    assert!(l.letter_to_line());
    l.b.rig.restart(None);
    l.said();
    assert!(!l.letter_to_line(), "unheard since, so shut");
}

#[test]
fn a_line_change_or_a_repeated_word_never_closes_the_others_again() {
    let l = Lines::new();
    let closes = || {
        (l.said().into_iter())
            .filter(|s| matches!(s, Said::FillClose | Said::ClipClose | Said::Close))
    };
    l.line(Some(PanelLine::None));
    l.said();
    l.line(Some(PanelLine::Private));
    assert_eq!(closes().count(), 0, "the Voice panel's new line");
    l.b.send(&ClipPanel { open: true });
    l.said();
    l.b.send(&ClipPanel { open: true });
    assert_eq!(closes().count(), 0, "the clipboard panel's repeated word");
}
