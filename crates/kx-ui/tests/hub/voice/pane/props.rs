//! The panel's place over any keyboard, size and run of bar states: on the screen, off the bar's room and the keyboard
//! while it fits whole, and never moved or shrunk by a bar that shows, grows or hides.

use super::{H, ROOM, W, bar_box, floor, meets, placed, shows, taken, theme};
use crate::main_screen;
use crate::voice::listening_bar;
use kx_module_api::ports::{
    BarHint, BarNote, BarPlace, BarText, Fact, Listening, Rect, VoiceBar, VoiceText,
};
use proptest::prelude::*;

/// The keyboard module's defaults, whose `presets` are the sizes S, M and L.
const KEYBOARD: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../kx-mod-keyboard/defaults.toml"
));
/// Sizes the bar takes inside its room, in Qt units: Listening, with its warning line, and a text of one line and two.
const FORMS: [[f64; 2]; 4] = [[500.0, 38.0], [650.0, 65.0], [650.0, 58.0], [650.0, 96.0]];
/// How many bar states `state` gives.
const STATES: usize = 6;
/// Cases each property tries.
const CASES: u32 = 128;

/// The sizes S, M and L the panel scales by, from the keyboard's presets.
fn sizes() -> Vec<f64> {
    let table: toml::Table = KEYBOARD.parse().expect("the keyboard defaults parse");
    let presets = table["presets"].as_array().expect("the presets are a list");
    presets.iter().filter_map(toml::Value::as_float).collect()
}

fn place() -> impl Strategy<Value = BarPlace> {
    prop_oneof![
        Just(BarPlace::Above),
        Just(BarPlace::Bottom),
        Just(BarPlace::Top)
    ]
}

/// A keyboard box wholly on the main screen.
fn keyboard() -> impl Strategy<Value = Rect> {
    let s = main_screen().rect;
    (0..s.w, 0..s.h)
        .prop_flat_map(move |(x, y)| (Just(x), Just(y), 1..=s.w - x, 1..=s.h - y))
        .prop_map(|(x, y, w, h)| Rect { x, y, w, h })
}

/// Bar state `i`: hidden, listening, listening with a card's warning, writing, a text, else a note.
fn state(i: usize) -> VoiceBar {
    let VoiceBar::Listening(plain) = listening_bar() else {
        panic!("a listening bar")
    };
    let warn = Fact {
        id: "free-allowance".to_owned(),
        args: Vec::new(),
        warn: true,
    };
    let text = BarText {
        text: VoiceText::Masked,
        hint: Some(BarHint::Password),
        undo: true,
    };
    let note = BarNote {
        hint: BarHint::Nothing,
        act: None,
        mic: false,
    };
    match i {
        0 => VoiceBar::Hidden,
        1 => VoiceBar::Listening(plain),
        2 => VoiceBar::Listening(Listening {
            warn: Some(warn),
            ..plain
        }),
        3 => VoiceBar::Transcribing,
        4 => VoiceBar::Text(text),
        _ => VoiceBar::Note(note),
    }
}

/// True when the panel at `fit` takes its whole size.
fn whole(fit: f64) -> bool {
    (fit - 1.0).abs() < f64::EPSILON
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// For any place, keyboard and size, the panel lands inside the work area's edge gap, and whenever it fits whole it
    /// covers neither the bar's room nor the keyboard.
    #[test]
    fn the_panel_stays_on_the_screen_and_off_the_bar_and_the_keyboard(
        place in place(),
        kb in keyboard(),
        size in prop::sample::select(sizes()),
    ) {
        let (rig, _heard) = placed(place);
        let bar = bar_box(&rig, Some(kb), ROOM);
        let (w, h) = (W * size, H * size);
        let p = rig.hub.voice_panel_at(Some(kb), ROOM, w, h).expect("a spot");
        let t = taken(p, w, h);
        let ([_, edge], least) = theme();
        prop_assert!(t.x >= edge && t.x + t.w <= 1920 - edge, "{:?}", t);
        prop_assert!(t.y >= edge && t.y + t.h <= floor() - edge, "{:?}", t);
        prop_assert!(p.fit >= least && p.fit <= 1.0, "{:?}", p);
        if !meets(bar, kb) && whole(p.fit) {
            prop_assert!(!meets(t, bar) && !meets(t, kb), "{:?} by {:?} and {:?}", t, bar, kb);
        }
    }

    /// For any place, keyboard or none, and run of bar states and sizes inside its room, the panel keeps one spot and
    /// fit, and while it fits whole no bar clear of the keyboard covers it, even one that takes a spot its room could not.
    #[test]
    fn a_bar_that_shows_or_grows_never_moves_or_shrinks_the_panel(
        place in place(),
        kb in prop::option::of(keyboard()),
        steps in prop::collection::vec((0..STATES, 0..FORMS.len()), 1..8),
    ) {
        let (rig, heard) = placed(place);
        let first = rig.hub.voice_panel_at(kb, ROOM, W, H).expect("a spot");
        for (i, form) in steps {
            shows(&heard, place, state(i));
            let bar = bar_box(&rig, kb, FORMS[form]);
            let p = rig.hub.voice_panel_at(kb, ROOM, W, H).expect("a spot");
            prop_assert_eq!(p, first);
            if kb.is_none_or(|k| !meets(bar, k)) && whole(p.fit) {
                prop_assert!(!meets(taken(p, W, H), bar), "{:?} by {:?}", p, bar);
            }
        }
    }
}
