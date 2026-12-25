//! A start and its end over the real windows (ADR-0118), on a clock that never moves: until the keyboard drew a later
//! copy is answered at once, then only by the turn of Qt's loop that did what it asked; windows made again start anew.

use crate::rebuild::{back, lose, marks, rebuilt};
use crate::rig::{Outcome, Rig, wait};
use cxx::UniquePtr;
use cxx_qt_lib::{QGuiApplication, QString};
use kx_module_api::Mono;
use kx_platform::ui::{Answer, Asked, Command, Tray};
use kx_platform_fake::FakeClock;
use kx_ui::i18n::keys::WINDOW_KEYBOARD;
use kx_ui::{Hub, Shell, Starting, UiSettings};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

/// The title of the window that draws the tray's picture: it has none, and no other window that shows lacks one.
const TRAY_PICTURE: &str = "";

/// Begins `hub`'s start with the set time of `settings`, which never ends by itself.
pub(crate) fn begin(hub: &Hub, settings: &UiSettings) {
    let clock = Arc::new(FakeClock::new(Mono::default()));
    hub.starts(Starting::of(clock, settings));
}

/// A later copy's Show, handed to the hub as the app's relay does, and how many answers it got.
struct Later(Arc<AtomicUsize>);

impl Later {
    /// Asks `hub`.
    fn ask(hub: &Hub) -> Self {
        let given = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&given);
        let answer = Answer::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        let command = Command::Show;
        hub.asked(Asked { command, answer });
        Self(given)
    }

    /// How many answers came.
    fn answers(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }

    /// Waits for its one answer, `when` telling the step.
    fn answered(&self, app: &mut UniquePtr<QGuiApplication>, when: &str) -> Outcome {
        wait(app, &format!("the answer {when}"), || self.answers() == 1)
    }
}

/// A later copy is answered at once, as this one still starts.
fn at_once(rig: &Rig, when: &str) -> Outcome {
    match Later::ask(&rig.hub).answers() {
        1 => Ok(()),
        n => Err(format!("{n} answers at once {when}")),
    }
}

/// A later copy is answered only once Qt's loop ran, so a loop that hangs shows.
pub(crate) fn by_the_loop(app: &mut UniquePtr<QGuiApplication>, rig: &Rig, when: &str) -> Outcome {
    let later = Later::ask(&rig.hub);
    match later.answers() {
        0 => later.answered(app, when),
        _ => Err(format!("answered before Qt's loop ran, {when}")),
    }
}

/// What the ear asks as each frame is out, while a step gives it, and what it heard.
#[derive(Default)]
struct Ear {
    hub: Option<Arc<Hub>>,
    /// The title of each window that drew, oldest first, and whether a later copy was answered at once right then.
    frames: Vec<(String, bool)>,
}

/// The one ear, which Qt calls on this thread.
static EAR: LazyLock<Mutex<Ear>> = LazyLock::new(Mutex::default);

fn ear() -> MutexGuard<'static, Ear> {
    EAR.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Window `title` drew a frame.
fn framed(title: &QString) {
    let mut ear = ear();
    let at_once = ear
        .hub
        .as_ref()
        .is_some_and(|h| Later::ask(h).answers() == 1);
    ear.frames.push((title.to_string(), at_once));
}

/// Listens to every window made from now on; call it once, after Qt's app object and before the windows.
pub(crate) fn listen(rig: &Rig) {
    kx_ui::hear_frames(framed);
    asks(rig, true);
}

/// Forgets what the ear heard; from now on it asks the hub of `rig` at each frame when `on`.
pub(crate) fn asks(rig: &Rig, on: bool) {
    *ear() = Ear {
        hub: on.then(|| rig.hub.clone()),
        frames: Vec::new(),
    };
}

/// Runs Qt's loop until the window whose title has key `key` drew.
pub(crate) fn drew(app: &mut UniquePtr<QGuiApplication>, rig: &Rig, key: &'static str) -> Outcome {
    let title = rig.hub.i18n().text(key);
    wait(app, &format!("the first frame of {title}"), || {
        ear().frames.iter().any(|(t, _)| *t == title)
    })
}

/// Runs Qt's loop until the keyboard drew: each window that drew before it left the start on. Those windows' titles.
fn until_drawn(app: &mut UniquePtr<QGuiApplication>, rig: &Rig) -> Result<Vec<String>, String> {
    let came = drew(app, rig, WINDOW_KEYBOARD);
    let frames = std::mem::take(&mut *ear()).frames;
    came?;
    let title = rig.hub.i18n().text(WINDOW_KEYBOARD);
    let before = frames.into_iter().take_while(|(t, _)| *t != title);
    let (on, over): (Vec<_>, Vec<_>) = before.partition(|(_, at_once)| *at_once);
    if let Some((title, _)) = over.first() {
        return Err(format!(
            "the start was over at a frame of {title:?}, before the keyboard's"
        ));
    }
    Ok(on.into_iter().map(|(title, _)| title).collect())
}

/// The app's own start: answered at once until the keyboard drew, the tray picture's frame before it included, then by
/// the loop alone.
pub(crate) fn first(app: &mut UniquePtr<QGuiApplication>, rig: &Rig) -> Outcome {
    at_once(rig, "before the loop")?;
    let before = until_drawn(app, rig)?;
    if !before.iter().any(|title| title == TRAY_PICTURE) {
        return Err(format!("only {before:?} drew before the keyboard"));
    }
    by_the_loop(app, rig, "after the keyboard's first frame")
}

/// Windows made again after a loss: what the last ones still owed is answered, and they are a start until the keyboard
/// drew.
pub(crate) fn again(app: &mut UniquePtr<QGuiApplication>, shell: &mut Shell, rig: &Rig) -> Outcome {
    let was = marks(rig);
    lose(app, shell)?;
    let owed = Later::ask(&rig.hub);
    if owed.answers() != 0 {
        return Err("answered by windows that never ran again".into());
    }
    rebuilt(shell)?;
    at_once(rig, "while the windows are made again")?;
    asks(rig, true);
    until_drawn(app, rig)?;
    owed.answered(app, "the last windows owed")?;
    by_the_loop(app, rig, "after the new windows drew")?;
    back(app, rig, was)
}

/// The same with a tray that asks for no picture, so none draws first.
pub(crate) fn untrayed(
    app: &mut UniquePtr<QGuiApplication>,
    shell: &mut Shell,
    rig: &Rig,
) -> Outcome {
    let px = rig.tray.icon_px();
    rig.tray.set_px(0);
    again(app, shell, rig)?;
    rig.tray.set_px(px);
    Ok(())
}
