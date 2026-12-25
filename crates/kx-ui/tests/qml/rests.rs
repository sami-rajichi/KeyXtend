//! A pointer that rests on the app's own windows, where the system tells no leave: a button's name on the keyboard goes,
//! and the voice bar, which the pointer keeps open, still counts it as over it.

use super::{TICK_MS, TICK_URL, TICKS, timer};
use cxx::UniquePtr;
use cxx_qt_lib::QGuiApplication;
use kx_module_api::Bus;
use kx_module_api::ports::{
    BarHint, BarNote, BarPlace, FaceAction, FaceError, FaceReply, KeyboardFace, VoiceAct, VoiceBar,
    VoiceClick, VoicePage, VoiceView,
};
use kx_test_support::host::{FakeCore, FakeHost};
use kx_ui::i18n::keys::{WINDOW_KEYBOARD, WINDOW_TIP, WINDOW_VOICE};
use kx_ui::{Hub, MANIFEST, Still, UiSettings, point_at, titled_shown};
use serde_json::Value;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// The keyboard module's golden board and state, from this crate, and its row height, which nothing here reads.
const GOLDEN: &str = "../kx-mod-keyboard/tests/golden";
const ROW_PX: f64 = 30.0;
/// Where the keyboard sits, in physical pixels.
const AT: [i32; 2] = [300, 600];
/// How long the pointer rests before a name shows, and before it counts as gone, in ms.
const TIP_MS: u64 = 20;
const STILL_MS: u64 = 200;
/// How many ticks a hover must last to count as kept: several times that rest.
const KEPT: u64 = 5 * STILL_MS / TICK_MS as u64;
/// A place on no window of ours, in the window's own units.
const OFF: i32 = -50;

/// A keyboard that stays as its golden files draw it.
struct Face {
    board: String,
    state: String,
}

impl Face {
    fn new() -> Result<Self, String> {
        let state = golden("state-en.json")?;
        let mut state: Value = serde_json::from_str(&state).map_err(|e| e.to_string())?;
        state["at"] = serde_json::json!({ "x": AT[0], "y": AT[1] });
        Ok(Self {
            board: golden("board.json")?,
            state: state.to_string(),
        })
    }

    /// The middle of the scroll pad, which shows its name, in the window's units.
    fn pad(&self) -> Result<(i32, i32), String> {
        let board: Value = serde_json::from_str(&self.board).map_err(|e| e.to_string())?;
        let side = |k: &str| board["dpad"][k].as_f64().ok_or("the board has no pad");
        let (x, y, r) = (side("x")?, side("y")?, side("w")? / 2.0);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a place on the keyboard is a small number"
        )]
        let at = ((x + r) as i32, (y + r) as i32);
        Ok(at)
    }
}

/// A golden file's text.
fn golden(name: &str) -> Result<String, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN);
    std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))
}

impl KeyboardFace for Face {
    fn board_json(&self) -> String {
        self.board.clone()
    }
    fn state_json(&self, _: usize) -> String {
        self.state.clone()
    }
    fn lang(&self) -> String {
        "en".to_owned()
    }
    fn row_px(&self) -> f64 {
        ROW_PX
    }
    fn act(&self, _: FaceAction) -> Result<FaceReply, FaceError> {
        Ok(FaceReply::default())
    }
}

/// Runs Qt's loop tick by tick until `done` holds; the error names `what` did not happen.
fn until(
    app: &mut UniquePtr<QGuiApplication>,
    what: &str,
    done: impl Fn() -> bool,
) -> Result<(), String> {
    for _ in 0..TICKS {
        if done() {
            return Ok(());
        }
        app.as_mut().map(|a| a.exec());
    }
    Err(format!("{what}, within {TICKS} ticks"))
}

/// Runs Qt's loop for as many ticks as a kept hover must last.
fn rest(app: &mut UniquePtr<QGuiApplication>) {
    for _ in 0..KEPT {
        app.as_mut().map(|a| a.exec());
    }
}

/// Moves the pointer to `at` on the window titled `title`.
fn move_to(title: &str, at: (i32, i32)) -> Result<(), String> {
    let there = point_at(title, at.0, at.1, false, false);
    there
        .then_some(())
        .ok_or_else(|| format!("no window is titled {title}"))
}

/// Shows the keyboard, then rests a pointer on it and on the voice bar, first with no word of a rest.
pub(crate) fn in_the_app(
    app: &mut UniquePtr<QGuiApplication>,
    hub: &Arc<Hub>,
) -> Result<(), String> {
    let _tick = timer(TICK_MS, 0, TICK_URL, true)?;
    let mut host = FakeHost::new(&MANIFEST);
    let face = Arc::new(Face::new()?);
    let settings = UiSettings {
        tip_ms: TIP_MS,
        ..UiSettings::from_defaults().map_err(|e| e.to_string())?
    };
    hub.attach(settings, face.clone(), host.handle());
    name_goes(app, hub, face.pad()?)?;
    bar_stays(app, hub)
}

/// A button's name on the keyboard stays while nothing tells of a rest, and goes once the pointer rests.
fn name_goes(
    app: &mut UniquePtr<QGuiApplication>,
    hub: &Hub,
    pad: (i32, i32),
) -> Result<(), String> {
    let [keyboard, tip] = [WINDOW_KEYBOARD, WINDOW_TIP].map(|k| hub.i18n().text(k));
    until(app, "the keyboard did not show", || titled_shown(&keyboard))?;
    move_to(&keyboard, pad)?;
    until(app, "the scroll pad's name did not show", || {
        titled_shown(&tip)
    })?;
    rest(app);
    if !titled_shown(&tip) {
        return Err("the name went though nothing told of a rest".into());
    }
    let _still = Still::after(STILL_MS).ok_or("nothing watches the pointer")?;
    move_to(&keyboard, (pad.0 + 1, pad.1))?;
    until(app, "the name of a resting pointer did not go", || {
        !titled_shown(&tip)
    })
}

/// The voice module's view with `bar` and no panel.
fn view(bar: VoiceBar) -> VoiceView {
    VoiceView::new(VoicePage {
        round: 1,
        bar,
        panel: None,
        place: BarPlace::Above,
        sounds: false,
        mark: None,
    })
}

/// The voice bar hears of the pointer as it comes and as it goes, and of no other end while it rests.
fn bar_stays(app: &mut UniquePtr<QGuiApplication>, hub: &Arc<Hub>) -> Result<(), String> {
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let over = Arc::new(Mutex::new(Vec::new()));
    let told = over.clone();
    let _acts = bus
        .subscribe(move |a: &VoiceAct| {
            if let (VoiceClick::Over(on), Ok(mut told)) = (&a.click, told.lock()) {
                told.push(*on);
            }
        })
        .map_err(|e| e.to_string())?;
    let _heard = hub.listen(&bus).map_err(|e| e.to_string())?;
    let shows = |bar| bus.publish(&view(bar)).map_err(|e| e.to_string());
    shows(VoiceBar::Note(BarNote {
        hint: BarHint::Nothing,
        act: None,
        mic: false,
    }))?;
    let bar = hub.i18n().text(WINDOW_VOICE);
    until(app, "the voice bar did not show", || titled_shown(&bar))?;
    let heard = || over.lock().map_or_default(|o| o.clone());
    let _still = Still::after(STILL_MS).ok_or("nothing watches the pointer")?;
    move_to(&bar, (10, 10))?;
    until(app, "the bar did not hear of the pointer", || {
        heard() == [true]
    })?;
    rest(app);
    if heard() != [true] {
        return Err("the voice bar lost a pointer that rests on it".into());
    }
    move_to(&bar, (OFF, OFF))?;
    until(app, "the bar did not hear that the pointer went", || {
        heard() == [true, false]
    })?;
    shows(VoiceBar::Hidden)?;
    until(app, "the voice bar did not go", || !titled_shown(&bar))
}
