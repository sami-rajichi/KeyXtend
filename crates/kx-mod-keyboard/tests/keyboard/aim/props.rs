//! Properties over random line words, keys, clicks and picks, with Quick-fill or the Voice panel in place: a word for a
//! line never reaches the app, nor one for the app while a line is aimed at, the Voice panel takes every key but Esc
//! only while its key line or search is aimed at, and the last line told is the one in effect.

use super::forms::search;
use super::picks::chip;
use super::told::{Ears, Said, quiet};
use super::{ESC, Heard, KEYS, Quick};
use crate::assist::ear;
use kx_module_api::Subscription;
use kx_module_api::ports::{FaceAction, PanelKey, PanelLine, VoiceLine, VoiceLineKey};
use kx_platform_fake::Stroke;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use std::sync::{Arc, Mutex, PoisonError};

/// Random runs per property.
const CASES: u32 = 256;
/// Most steps in one run.
const MAX_STEPS: usize = 40;
/// What a pick erases.
const ERASE: u16 = 1;
/// What a pick types.
const WORD: &str = "ab ";

/// One thing that happens to the keyboard.
#[derive(Clone, Debug)]
enum Step {
    /// Quick-fill opens or closes.
    Open(bool),
    /// Its module says this line shows.
    Line(PanelLine),
    /// The voice module says its panel shows this line, or `None` once it closed.
    Voice(Option<PanelLine>),
    /// A key of each kind is clicked.
    Key(&'static str),
    /// A pick for a line, or for the app.
    Pick(bool),
    /// A click outside our windows.
    Away,
    /// A click on the panel's line.
    Aim,
    /// The relabel timer runs.
    Relabel,
}

/// A line a panel's module may say shows.
fn line() -> impl Strategy<Value = PanelLine> {
    prop_oneof![
        Just(search("")),
        Just(search("a")),
        Just(search("ab ")),
        Just(PanelLine::Private),
        Just(PanelLine::None),
    ]
}

/// A random step.
fn step() -> impl Strategy<Value = Step> {
    let voice = prop_oneof![3 => line().prop_map(Some), 1 => Just(None)];
    prop_oneof![
        1 => any::<bool>().prop_map(Step::Open),
        3 => line().prop_map(Step::Line),
        2 => voice.prop_map(Step::Voice),
        3 => select(KEYS.to_vec()).prop_map(Step::Key),
        3 => any::<bool>().prop_map(Step::Pick),
        1 => Just(Step::Away),
        1 => Just(Step::Aim),
        1 => Just(Step::Relabel),
    ]
}

/// The keyboard as `quiet` gives it, with what prediction and the Voice panel's module hear.
struct Kit {
    q: Quick,
    ears: Ears,
    voice: Arc<Mutex<Vec<PanelKey>>>,
    _ear: Subscription,
}

impl Kit {
    /// The keyboard started quiet, the Voice panel's module heard from here on.
    fn new() -> Self {
        let (q, ears) = quiet();
        let voice = Arc::default();
        let hears = ear(&q.b.bus, &voice, |e: &VoiceLineKey| e.0.clone());
        Self {
            q,
            ears,
            voice,
            _ear: hears,
        }
    }

    /// What went out since the last look.
    fn seen(&self) -> Seen {
        let voice = std::mem::take(&mut *self.voice.lock().unwrap_or_else(PoisonError::into_inner));
        Seen {
            strokes: self.q.strokes(),
            said: self.ears.take(),
            heard: self.q.heard(),
            voice,
        }
    }

    /// Does `step`.
    fn apply(&self, step: &Step) {
        let q = &self.q;
        match step {
            Step::Open(open) => q.open(*open),
            Step::Line(line) => q.line(line.clone()),
            Step::Voice(line) => q.b.send(&VoiceLine(line.clone())),
            Step::Key(id) => {
                q.b.rig.tap(id).unwrap();
            }
            Step::Pick(line) => q.pick(ERASE, WORD, *line),
            Step::Away => q.away(),
            Step::Aim => {
                q.aim();
            }
            Step::Relabel => {
                q.b.rig.act(FaceAction::Relabel).unwrap();
            }
        }
    }
}

/// What went out during a step: to the app, to prediction, to Quick-fill and to the Voice panel.
struct Seen {
    strokes: Vec<Stroke>,
    said: Vec<Said>,
    heard: Vec<Heard>,
    voice: Vec<PanelKey>,
}

/// True when `said` holds a piece.
fn told_a_piece(said: &[Said]) -> bool {
    said.iter().any(|s| matches!(s, Said::Piece(_)))
}

/// The last line told in `said`, or `last` when none was.
fn last_line(said: &[Said], last: PanelLine) -> PanelLine {
    let told = said.iter().rev().find_map(|s| match s {
        Said::Line(line) => Some(line.clone()),
        Said::Piece(_) => None,
    });
    told.unwrap_or(last)
}

/// The panel in our place.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Shown {
    Fill,
    Voice,
}

/// The panel in place and its line, as their modules said.
#[derive(Default)]
struct Model {
    open: Option<Shown>,
    line: PanelLine,
}

impl Model {
    /// Follows what `step` says: one panel holds the place, a new one shows no line yet, and a word for a panel not in
    /// place changes nothing.
    fn follow(&mut self, step: &Step) {
        match step {
            Step::Open(true) => self.show(Shown::Fill),
            Step::Open(false) => self.shut(Shown::Fill),
            Step::Line(line) if self.open == Some(Shown::Fill) => self.line = line.clone(),
            Step::Voice(Some(line)) => {
                self.show(Shown::Voice);
                self.line = line.clone();
            }
            Step::Voice(None) => self.shut(Shown::Voice),
            _ => {}
        }
    }

    /// `panel` takes the place, with no line yet unless it held it already.
    fn show(&mut self, panel: Shown) {
        if self.open != Some(panel) {
            self.line = PanelLine::None;
        }
        self.open = Some(panel);
    }

    /// `panel` closes, if it holds the place.
    fn shut(&mut self, panel: Shown) {
        if self.open == Some(panel) {
            *self = Self::default();
        }
    }

    /// The panel that takes key `id` while aimed at: Quick-fill every key, the Voice panel every key but Esc on its key
    /// line or search alone.
    fn taker(&self, id: &str) -> Option<Shown> {
        let keyed = matches!(self.line, PanelLine::Private | PanelLine::Search(_));
        self.open
            .filter(|p| *p == Shown::Fill || (keyed && id != ESC))
    }
}

/// The checks of a key that `taker` takes, or none: a panel's key never reaches the app and the Voice panel hears its
/// own once; a key no panel takes reaches the app and the Voice panel hears nothing.
fn check_key(taker: Option<Shown>, seen: &Seen) -> Result<(), TestCaseError> {
    let Some(panel) = taker else {
        prop_assert!(
            !seen.strokes.is_empty(),
            "a key no panel takes missed the app"
        );
        prop_assert!(
            seen.voice.is_empty(),
            "the Voice panel heard a key it leaves"
        );
        return Ok(());
    };
    prop_assert!(seen.strokes.is_empty(), "a panel key reached the app");
    prop_assert!(!told_a_piece(&seen.said), "a panel key told a piece");
    let want = usize::from(panel == Shown::Voice);
    prop_assert_eq!(
        seen.voice.len(),
        want,
        "the Voice panel hears its own keys alone"
    );
    Ok(())
}

/// The checks of a pick for a line when `line`, else for the app, with `lined` when a line was aimed at: a word for a
/// line never reaches the app and is one panel key or none, and one for the app goes nowhere while a line is aimed at.
fn check_pick(line: bool, lined: bool, seen: &Seen) -> Result<(), TestCaseError> {
    if !line {
        prop_assert!(
            seen.voice.is_empty(),
            "a word for the app reached the Voice panel"
        );
        prop_assert!(
            !lined || seen.strokes.is_empty(),
            "a word for the app went while a line was aimed"
        );
        prop_assert!(!lined || !told_a_piece(&seen.said));
        return Ok(());
    }
    prop_assert!(seen.strokes.is_empty(), "a word for a line reached the app");
    prop_assert!(!told_a_piece(&seen.said), "a word for a line told a piece");
    let voice = seen.voice.iter().cloned().map(Heard::Key);
    let keys: Vec<_> = seen.heard.iter().cloned().chain(voice).collect();
    let one = [Heard::Key(chip(ERASE, WORD))];
    prop_assert!(
        keys.is_empty() || keys == one,
        "a word for a line is one key or none"
    );
    Ok(())
}

/// The checks of one step, with `aimed` before it and `model` after it: what reached the app, the panels and prediction.
fn check(
    kit: &Kit,
    step: &Step,
    aimed: bool,
    model: &Model,
    last: &mut PanelLine,
) -> Result<(), TestCaseError> {
    let seen = kit.seen();
    match step {
        Step::Key(id) => check_key(model.taker(id).filter(|_| aimed), &seen)?,
        Step::Pick(line) => check_pick(*line, aimed && model.line != PanelLine::None, &seen)?,
        _ => prop_assert!(
            seen.voice.is_empty(),
            "the Voice panel heard what no key or word sent"
        ),
    }
    *last = last_line(&seen.said, last.clone());
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn a_pick_or_a_key_goes_only_where_the_aim_and_the_line_send_it(steps in vec(step(), 1..MAX_STEPS)) {
        let kit = Kit::new();
        let (mut last, mut model) = (PanelLine::None, Model::default());
        for step in &steps {
            // The state read settles the aim, and may tell that it left.
            let aimed = kit.q.aimed();
            last = last_line(&kit.ears.take(), last);
            kit.apply(step);
            model.follow(step);
            check(&kit, step, aimed, &model, &mut last)?;
        }
        let aimed = kit.q.aimed();
        last = last_line(&kit.ears.take(), last);
        let want = if aimed { model.line } else { PanelLine::None };
        prop_assert_eq!(last, want, "the last line told is the one in effect");
    }
}
