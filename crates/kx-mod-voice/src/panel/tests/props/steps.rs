//! The steps the panel's property test draws: clicks now and late, Compare's text picks and the texts the ui tells,
//! keys to its lines, Compare's notes, a dictation and the panel opening again.

use kx_module_api::ports::{
    BarButton, CloudLine, FetchButton, PanelButton, PanelKey, SetTexts, SpeechDone, SpeechError,
    SpeechNote, SpeechStage, VoiceClick, VoiceTab,
};
use kx_module_api::{Redacted, Zeroizing};
use proptest::prelude::*;
use proptest::sample::select;

use crate::compare::tests::SET;
use crate::panel::rig::MAX_CHIP;

/// The highest row place a click names, past a page's rows.
const MAX_ROW: u8 = 7;
/// The most rows a page the ui tells holds.
const MAX_PAGE_ROWS: u8 = 6;
/// The most rounds a late click lags.
const MAX_LAG: u32 = 4;
/// The highest set text place a click names, past the texts the ui tells.
const MAX_TEXT: u8 = 6;

/// One thing the panel meets.
#[derive(Clone, Debug)]
pub(super) enum Step {
    /// A click on the view drawn now.
    Click(VoiceClick),
    /// A click on the view this many rounds back, as a slow finger sends it.
    Late(VoiceClick, u32),
    /// A key to the line aimed at.
    Key(PanelKey),
    /// A note to Compare's last run.
    Note(SpeechNote),
    /// A dictation runs, and Try again can act.
    Facts(bool, bool),
    /// The panel opens again.
    Open,
}

/// The keys a line may take.
fn keys() -> Vec<PanelKey> {
    let text = |t: &str| PanelKey::Text(Redacted::new(t.to_owned()));
    let word = PanelKey::Word {
        erase: 1,
        text: Redacted::new(SET.to_owned()),
    };
    let moves = [
        PanelKey::Erase,
        PanelKey::Delete,
        PanelKey::Left,
        PanelKey::Right,
    ];
    let ends = [PanelKey::Tick, PanelKey::Enter, PanelKey::Esc, PanelKey::Up];
    [text("a"), text("س"), word]
        .into_iter()
        .chain(moves)
        .chain(ends)
        .collect()
}

/// The notes Compare's run may tell.
fn notes() -> Vec<SpeechNote> {
    let done = SpeechDone {
        pieces: 1,
        sound_ms: 4_000,
        wait_ms: 900,
        load_ms: 0,
        memory_mb: 800,
        card: false,
    };
    let text = Redacted::new(Zeroizing::new(SET.to_owned()));
    vec![
        SpeechNote::Heard,
        SpeechNote::Level(1),
        SpeechNote::Stage(SpeechStage::Limit),
        SpeechNote::Piece { index: 0, text },
        SpeechNote::Done(done),
        SpeechNote::Wiped,
        SpeechNote::Fault(SpeechError::BadFile),
        SpeechNote::Fault(SpeechError::NoSound),
    ]
}

/// Any click, live, dimmed or past what a page draws.
fn click() -> impl Strategy<Value = VoiceClick> {
    let set = |(s, at): (bool, u8)| {
        let set = Redacted::new(if s { SET } else { "" }.to_owned());
        VoiceClick::Compare { set, at }
    };
    let told = |count| {
        let lang = "en".to_owned();
        VoiceClick::Texts(vec![SetTexts { lang, count }])
    };
    let fetch = |(row, button)| VoiceClick::Fetch { row, button };
    let at = Redacted::new(0);
    let aim = VoiceClick::Caret {
        line: CloudLine::Find,
        at,
    };
    prop_oneof![
        1 => (0..=MAX_PAGE_ROWS).prop_map(VoiceClick::Rows),
        3 => select(VoiceTab::ALL.to_vec()).prop_map(VoiceClick::Open),
        2 => any::<bool>().prop_map(|back| VoiceClick::Page { back }),
        4 => (0..MAX_ROW).prop_map(VoiceClick::Row),
        2 => (0..MAX_ROW, select(FetchButton::ALL.to_vec())).prop_map(fetch),
        1 => (0..MAX_ROW).prop_map(VoiceClick::Flip),
        2 => (0..MAX_ROW, any::<bool>()).prop_map(|(row, up)| VoiceClick::Step { row, up }),
        6 => select(PanelButton::ALL.to_vec()).prop_map(VoiceClick::Button),
        1 => (any::<bool>(), 0..=MAX_TEXT).prop_map(set),
        2 => (0..=MAX_TEXT).prop_map(VoiceClick::Text),
        1 => (0..=MAX_TEXT).prop_map(told),
        1 => any::<bool>().prop_map(VoiceClick::Confirm),
        1 => select(vec![BarButton::Stop, BarButton::Cancel]).prop_map(VoiceClick::Bar),
        2 => (0..=MAX_CHIP).prop_map(VoiceClick::Chip),
        2 => Just(aim),
    ]
}

/// Any step.
pub(super) fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        8 => click().prop_map(Step::Click),
        2 => (click(), 1..=MAX_LAG).prop_map(|(c, lag)| Step::Late(c, lag)),
        2 => select(keys()).prop_map(Step::Key),
        2 => select(notes()).prop_map(Step::Note),
        1 => (any::<bool>(), any::<bool>()).prop_map(|(d, a)| Step::Facts(d, a)),
        1 => Just(Step::Open),
    ]
}
