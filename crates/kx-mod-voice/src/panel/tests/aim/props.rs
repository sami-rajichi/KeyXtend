//! Property (ADR-0072): any run of line clicks, keys, chip clicks, page changes, a layout switch, a Compare Start and
//! Cancel, and the close gives the keyboard the search, with its text, only while the shown page's line is aimed; the
//! list keeps the held language exactly as long, and nothing is aimed or kept after the close.

use kx_module_api::Redacted;
use kx_module_api::ports::{LayoutChanged, PanelKey, PanelLine};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use super::super::picks::on_compare;
use super::*;
use crate::compare::tests::SET;
use crate::panel::rig::MAX_CHIP;

/// The most steps in one case.
const MAX_STEPS: usize = 40;
/// The letter the cases type.
const LETTER: &str = "a";

/// One thing the find line meets.
#[derive(Clone, Debug)]
enum Step {
    /// A click on the shown page's find line.
    Aim,
    /// A letter, Backspace or Enter from the keyboard.
    Key(PanelKey),
    /// A click on a chip by its place.
    Chip(u8),
    /// A tab opened from Home, or Back on `None`.
    Go(Option<VoiceTab>),
    /// Start on Compare with the set text.
    Start,
    /// Cancel, which ends a Compare run.
    Cancel,
    /// The layout in front switches between English and Arabic.
    Layout,
    /// The panel closes, then opens at Home.
    Close,
}

fn step() -> impl Strategy<Value = Step> {
    let keys = vec![
        PanelKey::Text(Redacted::new(LETTER.to_owned())),
        PanelKey::Erase,
        PanelKey::Enter,
    ];
    let tabs = vec![None, Some(VoiceTab::Models), Some(VoiceTab::Compare)];
    prop_oneof![
        4 => Just(Step::Aim),
        4 => select(keys).prop_map(Step::Key),
        2 => (0..=MAX_CHIP).prop_map(Step::Chip),
        3 => select(tabs).prop_map(Step::Go),
        1 => Just(Step::Start),
        1 => Just(Step::Cancel),
        2 => Just(Step::Layout),
        1 => Just(Step::Close),
    ]
}

/// What the case expects: the language the aimed line holds, and each page's typed search.
#[derive(Debug, Default)]
struct Model {
    held: Option<String>,
    texts: [String; 2],
}

/// The place of `page`'s search among the model's, Models' then Compare's; `None` on a page without one.
fn slot(page: Option<Page>) -> Option<usize> {
    match page? {
        Page::Tab(VoiceTab::Models) => Some(0),
        Page::Tab(VoiceTab::Compare) => Some(1),
        _ => None,
    }
}

/// The layout the case switches to from `front`.
fn other(front: &LayoutChanged) -> LayoutChanged {
    if front.iso == "ar" {
        Rig::new().front
    } else {
        arabic()
    }
}

/// A click on the view drawn now, its effects dropped, as a page's own checks cover them.
fn press(rig: &mut Rig, click: &VoiceClick) {
    rig.click(click);
}

/// Runs `step`, keeping `model` as the find line's rules say.
fn run(rig: &mut Rig, model: &mut Model, step: &Step) {
    let (page, listed) = (rig.panel.page(), rig.view().map(|v| v.lang.iso));
    let (busy, open) = (rig.panel.compare().busy(), rig.panel.run_open());
    match step {
        Step::Aim => {
            aim(rig);
            let compare = page == Some(Page::Tab(VoiceTab::Compare));
            if page == Some(Page::Tab(VoiceTab::Models)) || (compare && !open) {
                model.held = if model.held.is_some() { None } else { listed };
            }
        }
        Step::Key(key) => typed(rig, model, key, page),
        Step::Chip(at) => press(rig, &VoiceClick::Chip(*at)),
        Step::Go(tab) => press(
            rig,
            &tab.map_or(VoiceClick::Button(PanelButton::Back), VoiceClick::Open),
        ),
        Step::Start => press(
            rig,
            &VoiceClick::Compare {
                set: Redacted::new(SET.to_owned()),
                at: 0,
            },
        ),
        Step::Cancel => press(rig, &VoiceClick::Button(PanelButton::Cancel)),
        Step::Layout => rig.front = other(&rig.front),
        Step::Close => {
            rig.panel.close();
            rig.panel.open();
            *model = Model::default();
        }
    }
    if rig.panel.page() != page || (!busy && rig.panel.compare().busy()) {
        model.held = None;
    }
}

/// A key from the keyboard: the aimed line types a letter or erases one, and Enter lets it go.
fn typed(rig: &mut Rig, model: &mut Model, key: &PanelKey, page: Option<Page>) {
    rig.with(|p, f| p.line_key(key, f));
    if model.held.is_none() {
        return;
    }
    let text = slot(page).map(|at| &mut model.texts[at]);
    match (key, text) {
        (PanelKey::Text(t), Some(text)) => text.push_str(t.expose()),
        (PanelKey::Erase, Some(text)) => {
            text.pop();
        }
        (PanelKey::Enter, _) => model.held = None,
        _ => {}
    }
}

/// Checks what the keyboard and the list get against `model`.
fn check(rig: &mut Rig, model: &Model) -> Result<(), TestCaseError> {
    let page = rig.panel.page();
    let line = rig.with(|p, f| p.line(f));
    let aimed = (rig.panel.find.aimed(), rig.panel.picks.find.aimed());
    let shown = page.and_then(|_| rig.view()).map(|v| v.lang.iso);
    let models = page == Some(Page::Tab(VoiceTab::Models));
    prop_assert!(!aimed.0 || models, "the Models line holds off its page");
    prop_assert!(
        !aimed.1 || page == Some(Page::Tab(VoiceTab::Compare)),
        "Compare's holds off its page"
    );
    match (&model.held, slot(page).map(|at| &model.texts[at])) {
        (Some(iso), Some(text)) => {
            let want = PanelLine::Search(Redacted::new(text.clone()));
            prop_assert_eq!(line, Some(want));
            prop_assert_eq!(shown.as_ref(), Some(iso), "the held language");
        }
        (Some(_), None) => prop_assert!(false, "held off a find page"),
        (None, _) => {
            prop_assert!(!matches!(line, Some(PanelLine::Search(_))), "{:?}", line);
            if models {
                prop_assert_eq!(
                    shown,
                    Some(rig.front.iso.clone()),
                    "the list follows the layout"
                );
            }
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn the_search_reaches_the_keyboard_and_holds_the_language_only_while_aimed(
        steps in vec(step(), 1..MAX_STEPS),
    ) {
        let mut rig = on_compare();
        let mut model = Model::default();
        for step in &steps {
            run(&mut rig, &mut model, step);
            check(&mut rig, &model)?;
        }
        rig.panel.close();
        prop_assert_eq!(rig.with(|p, f| p.line(f)), None, "nothing after the close");
        prop_assert!(!rig.panel.find.aimed() && !rig.panel.picks.find.aimed());
        prop_assert_eq!((rig.panel.find.text(), rig.panel.picks.find.text()), ("", ""));
    }
}
