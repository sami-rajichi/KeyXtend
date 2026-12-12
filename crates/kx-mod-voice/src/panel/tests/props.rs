//! Any run of clicks on the panel, late ones included, keys to its lines, Compare's notes, a dictation and the panel
//! opening again: a dimmed button, stepper end, switch, download button or chip never acts, a click by place on rows or
//! chips that moved since is dropped, the shown page stays within its list, Close closes, and Compare runs only on its
//! page.

use super::super::options;
use super::super::rig::{Rig, card, row};
use super::*;
use crate::compare::Act;
use crate::flow::Lend;
use crate::settings::MODELS_DIR;
use kx_module_api::ports::{CompareMic, CompareSheet, OptionValue};
use proptest::collection::vec;
use proptest::prelude::*;
use steps::{Step, step};

mod steps;

/// History's texts, more than a page holds.
const TEXTS: u32 = 7;
/// A card's free memory, roomy enough for a check.
const CARD_MB: u32 = 4_096;
/// The most steps in one case.
const MAX_STEPS: usize = 60;

/// What a click that does nothing leaves as it was.
#[derive(Debug, PartialEq)]
struct Shot {
    page: Option<Page>,
    at: usize,
    ticks: Vec<Key>,
    note: Option<BarHint>,
    asked: bool,
    offer: Option<String>,
    browse: Option<std::path::PathBuf>,
    lend: Lend,
    fetches: crate::fetch::Fetches,
    /// Models' find row, then Compare's: its chip and aim as printed, then its text.
    finds: [String; 2],
    /// Compare's picked set text.
    text: Option<u8>,
}

fn shot(p: &Panel) -> Shot {
    Shot {
        page: p.page,
        at: p.at,
        ticks: p.ticks.clone(),
        note: p.note.clone(),
        asked: p.asked.is_some(),
        offer: p.offer.clone(),
        browse: p.browse.clone(),
        lend: p.compare.lend(),
        fetches: p.fetches.clone(),
        finds: [&p.find, &p.picks.find].map(|f| format!("{f:?} {}", f.text())),
        text: p.picks.text,
    }
}

/// True when `view` draws no live control for `click`.
fn dimmed(click: &VoiceClick, view: &VoicePanel) -> bool {
    let at = |r: &u8| usize::from(*r);
    match (click, &view.sheet) {
        (VoiceClick::Button(b), _) => !view.acts.contains(b),
        (VoiceClick::Step { row, up }, VoiceSheet::Options(rows)) => {
            (rows.get(at(row))).is_none_or(|r| !r.live || at_end(r.value, *up))
        }
        (VoiceClick::Flip(row), VoiceSheet::Options(rows)) => (rows.get(at(row)))
            .is_none_or(|r| !r.live || !matches!(r.value, OptionValue::Switch(_))),
        (VoiceClick::Fetch { row, button }, VoiceSheet::Models(sheet)) => {
            let fetch = sheet.rows.get(at(row)).and_then(|r| r.fetch);
            fetch.is_none_or(|f| match button {
                FetchButton::Pause => f.paused,
                FetchButton::Resume => !f.paused,
                FetchButton::Cancel => false,
            })
        }
        (VoiceClick::Chip(c), _) => at(c) >= chips(view).len(),
        // The texts take taps only while Compare shows them with its microphone closed.
        (VoiceClick::Text(_), sheet) => !matches!(
            sheet,
            VoiceSheet::Compare(CompareSheet::Ready {
                text: Some(_),
                mic: CompareMic::Closed,
                ..
            })
        ),
        (VoiceClick::Step { .. } | VoiceClick::Flip(_) | VoiceClick::Fetch { .. }, _) => true,
        _ => false,
    }
}

/// True when `value`'s minus (or plus when `up`) is dimmed, or it has none.
fn at_end(value: OptionValue, up: bool) -> bool {
    let ends = match value {
        OptionValue::Number { ends, .. }
        | OptionValue::Factor { ends, .. }
        | OptionValue::Choice { ends, .. } => ends,
        // The chosen chip picks nothing new.
        OptionValue::Pair { second, .. } => return second == up,
        OptionValue::Switch(_) | OptionValue::Hint => return true,
    };
    if up { ends.high } else { ends.low }
}

/// The chips `view`'s find row draws; none on a page without one.
fn chips(view: &VoicePanel) -> Vec<ModelChip> {
    match &view.sheet {
        VoiceSheet::Models(sheet) => sheet.find.chips.clone(),
        VoiceSheet::Compare(CompareSheet::Ready { find: Some(f), .. }) => f.chips.clone(),
        _ => Vec::new(),
    }
}

/// True for a click by place on a row or a chip, which names the ones it saw.
fn at_row(click: &VoiceClick) -> bool {
    matches!(
        click,
        VoiceClick::Row(_)
            | VoiceClick::Fetch { .. }
            | VoiceClick::Flip(_)
            | VoiceClick::Step { .. }
            | VoiceClick::Chip(_)
            | VoiceClick::Text(_)
    )
}

/// What the case saw so far.
#[derive(Default)]
struct Seen {
    /// The round the drawn page, rows or chips last changed.
    since: u32,
    face: (Option<Page>, Vec<Key>, Vec<ModelChip>),
    /// Compare's last run.
    take: u32,
}

impl Seen {
    /// Notes the page, rows and chips the rig drew last, in `view`.
    fn look(&mut self, rig: &Rig, view: Option<&VoicePanel>) {
        let chips = view.map(chips).unwrap_or_default();
        let face = (rig.panel.page, rig.panel.shown.clone(), chips);
        if face != self.face {
            (self.face, self.since) = (face, rig.round);
        }
    }
}

/// Writes `[voice]` key `key` as the actor does, but the models folder, which this rig does not read again.
fn set(rig: &mut Rig, key: &str, value: toml::Value) {
    if key == MODELS_DIR {
        return;
    }
    let mut table = options::values(&rig.settings);
    table.insert(key.to_owned(), value);
    if let Ok(settings) = toml::Value::Table(table).try_into() {
        rig.settings = settings;
    }
}

/// Clicks `click` on the view of `round`; one that must do nothing, as `still` says, leaves the panel as it was.
fn press(
    rig: &mut Rig,
    click: &VoiceClick,
    round: u32,
    still: bool,
) -> Result<Vec<Do>, TestCaseError> {
    let before = still.then(|| shot(&rig.panel));
    let out = rig.click_at(round, click);
    if let Some(before) = before {
        prop_assert!(out.is_empty(), "{click:?} acted: {out:?}");
        prop_assert_eq!(before, shot(&rig.panel), "{:?} changed the panel", click);
    }
    Ok(out)
}

/// Runs `step` on the view the ui draws now; a closed panel takes no click.
fn run(rig: &mut Rig, seen: &mut Seen, step: &Step) -> Result<Vec<Do>, TestCaseError> {
    let view = rig.view();
    seen.look(rig, view.as_ref());
    match (step, view) {
        (Step::Click(_) | Step::Late(..), None) => Ok(Vec::new()),
        (Step::Click(click), Some(view)) => press(rig, click, rig.round, dimmed(click, &view)),
        (Step::Late(click, lag), Some(_)) => {
            let round = rig.round.saturating_sub(*lag);
            press(rig, click, round, at_row(click) && round < seen.since)
        }
        (Step::Key(key), _) => Ok(rig.with(|p, f| p.line_key(key, f))),
        (Step::Note(note), _) => Ok(rig.panel.compare_note(seen.take, note.clone())),
        (Step::Facts(dictating, again), _) => {
            if !dictating || !rig.panel.compare().busy() {
                rig.dictating = *dictating;
            }
            rig.again = *again && !rig.dictating;
            Ok(Vec::new())
        }
        (Step::Open, _) => Ok(rig.panel.open()),
    }
}

/// Checks the panel after a step's effects `out`, carried out as the actor does.
fn after(rig: &mut Rig, seen: &mut Seen, out: Vec<Do>) -> Result<(), TestCaseError> {
    let closed = out.contains(&Do::Close);
    for done in out {
        match done {
            Do::Compare(Act::Open { take, .. }) => seen.take = take,
            Do::Set(key, value) => set(rig, key, value),
            Do::SetAll(values) => values.into_iter().for_each(|(k, v)| set(rig, &k, v)),
            _ => {}
        }
    }
    let page = rig.panel.page();
    prop_assert!(!closed || page.is_none(), "Close left the panel open");
    let busy = rig.panel.compare().busy();
    let compare = page == Some(Page::Tab(VoiceTab::Compare));
    prop_assert!(!busy || compare, "Compare runs on {:?}", page);
    let view = rig.view();
    if let Some(view) = &view {
        prop_assert!(view.pages.at < view.pages.count, "{:?}", view.pages);
        let per = rig.panel.rows.max(1);
        prop_assert!(rig.panel.shown.len() <= per, "more rows than a page holds");
        texts(rig, view, busy)?;
    }
    seen.look(rig, view.as_ref());
    Ok(())
}

/// Compare's picked text, drawn in `view`, is the run's while one records, else within the list.
fn texts(rig: &mut Rig, view: &VoicePanel, busy: bool) -> Result<(), TestCaseError> {
    let VoiceSheet::Compare(CompareSheet::Ready {
        text: Some(text), ..
    }) = view.sheet
    else {
        return Ok(());
    };
    let run = rig.panel.compare().plan().filter(|_| busy).map(|p| p.text);
    prop_assert!(run.is_none_or(|t| t == text), "a run keeps its text");
    let count = rig.with(|p, f| p.text_count(f));
    prop_assert!(busy || text < count, "the pick stays in the list");
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn a_dimmed_or_stale_click_never_acts_and_the_pages_hold(steps in vec(step(), 1..MAX_STEPS)) {
        let mut rig = Rig::foldered();
        rig.holds(&[row("parakeet-v3-q8"), row("whisper-small-q5km")]);
        rig.texts(TEXTS);
        rig.devices.push(card(CARD_MB));
        let mut seen = Seen::default();
        for step in &steps {
            let out = run(&mut rig, &mut seen, step)?;
            after(&mut rig, &mut seen, out)?;
        }
    }
}
