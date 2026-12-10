//! A new language reaches the windows as a new look does (ADR-0023): keys of a layout in another language run the
//! redraw steps once, so each shown window drops Qt's cached graphics and the free pages go back once, under `auto`
//! through the texts' wake and under a set `[ui] language` through the keys' own (`Wake::Layout`).

use crate::rig::{Outcome, QUIET, Rig, ticks, wait};
use cxx::UniquePtr;
use cxx_qt_lib::QGuiApplication;
use kx_ui::{UiSettings, released, wakes};

/// The language the face shows first and comes back to.
const HOME: &str = "en";
/// The languages the face switches to under `auto`, ending where it began.
const LANGS: [&str; 2] = ["fr", HOME];
/// The language the texts are set to, then the keys' languages shown under it, ending where they began.
const PIN: &str = "fr";
const KEYS: [&str; 2] = ["ar", HOME];

/// The wakes handled, redraw runs, give-backs and window releases so far, or how many more since a count.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Counts {
    pub(crate) handled: usize,
    pub(crate) relooks: usize,
    pub(crate) calls: usize,
    pub(crate) freed: usize,
}

impl Counts {
    /// The counts now, the give-backs as `rig`'s memory port heard them.
    pub(crate) fn now(rig: &Rig) -> Self {
        let (handled, relooks) = wakes();
        Self {
            handled,
            relooks,
            calls: rig.memory.calls(),
            freed: released(),
        }
    }

    /// How many more of each there are now than at `before`.
    pub(crate) fn since(rig: &Rig, before: Self) -> Self {
        let now = Self::now(rig);
        Self {
            handled: now.handled.saturating_sub(before.handled),
            relooks: now.relooks.saturating_sub(before.relooks),
            calls: now.calls.saturating_sub(before.calls),
            freed: now.freed.saturating_sub(before.freed),
        }
    }
}

/// Each switch to a layout in another language runs the redraw steps once, under `auto` and under a set language.
pub(crate) fn relanged(app: &mut UniquePtr<QGuiApplication>, rig: &mut Rig) -> Outcome {
    for iso in LANGS {
        redrew(app, rig, iso, iso, |r| r.face.set_lang(iso))?;
    }
    pinned(app, rig)
}

/// Texts set to `PIN`: keys in another language leave them so and still run the redraw steps once each; then the
/// texts follow the layout again.
fn pinned(app: &mut UniquePtr<QGuiApplication>, rig: &mut Rig) -> Outcome {
    let was = rig.hub.settings();
    let pin = UiSettings {
        language: PIN.to_owned(),
        ..was.clone()
    };
    redrew(app, rig, PIN, "the set language", |r| r.show(pin))?;
    for iso in KEYS {
        redrew(app, rig, PIN, iso, |r| r.face.set_lang(iso))?;
    }
    redrew(app, rig, HOME, "the language back to auto", |r| r.show(was))
}

/// Runs `step`, `what` in errors; once the texts speak `texts`, a window released and memory went back, the redraw
/// steps ran once and gave back once, and a few ticks later nothing more ran.
fn redrew(
    app: &mut UniquePtr<QGuiApplication>,
    rig: &mut Rig,
    texts: &str,
    what: &str,
    step: impl FnOnce(&mut Rig),
) -> Outcome {
    let before = Counts::now(rig);
    step(rig);
    wait(app, &format!("{what}: the release and give-back"), || {
        let more = Counts::since(rig, before);
        rig.hub.i18n().lang().tag == texts && more.freed > 0 && more.calls > 0
    })?;
    ticks(app, QUIET);
    match Counts::since(rig, before) {
        Counts {
            relooks: 1,
            calls: 1,
            ..
        } => Ok(()),
        more => Err(format!(
            "{what}: the redraw steps ran {} times and {} give-backs where one each was due",
            more.relooks, more.calls
        )),
    }
}
