//! The give-back's paths that run no redraw (ADR-0023), over a bus the rig's hub hears: a used latch's wake drops no
//! graphics and gives nothing back, and the clipboard panel's close gives back once, `[ui] clip_give_back_ms` later,
//! through the real `Ui.giveBack`. The step sets that wait itself, so the shipped default can change freely.

use crate::lang::Counts;
use crate::rig::{Outcome, QUIET, Rig, TICKS, ticks, ticks_ms, wait};
use cxx::UniquePtr;
use cxx_qt_lib::QGuiApplication;
use kx_module_api::ports::{ClipPage, ClipPanel, ClipView, Filter, LatchesUsed, Pages};
use kx_module_api::{Bus, Redacted};
use kx_test_support::host::FakeCore;
use kx_ui::{UiSettings, drawing};
use std::sync::Arc;

/// The clipboard panel's give-back wait the step sets, in ticks: several quiet checks long, so nothing goes back
/// during one, and well inside a step's limit.
const GIVE_TICKS: usize = 5 * QUIET;
const _: () = assert!(
    GIVE_TICKS < TICKS / 2,
    "the give-back must come well inside a step's limit"
);

/// The rig's hub hears a bus for these steps only, then the keyboard and the clipboard panel's give-backs run, with
/// the panel's wait set to `GIVE_TICKS`; the settings are put back after.
pub(crate) fn heard(app: &mut UniquePtr<QGuiApplication>, rig: &mut Rig) -> Outcome {
    // The listen ends as this returns, so later steps (rebuild, left, fonts) run with no bus as before; a step that
    // needs the bus belongs here, and the order in `rig::run` matters.
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let _heard = rig.hub.listen(&bus).map_err(|e| e.to_string())?;
    let was = rig.hub.settings();
    let give = UiSettings {
        clip_give_back_ms: ticks_ms(GIVE_TICKS),
        ..was.clone()
    };
    shown(app, rig, give, "the keyboard hearing the bus")?;
    latched(app, rig, &bus)?;
    closed(app, rig, &bus)?;
    shown(app, rig, was, "the settings put back")
}

/// Hands the hub `settings` and waits until the windows heard it; the error names `what`.
fn shown(
    app: &mut UniquePtr<QGuiApplication>,
    rig: &mut Rig,
    settings: UiSettings,
    what: &str,
) -> Outcome {
    let before = Counts::now(rig);
    rig.show(settings);
    wait(app, what, || Counts::since(rig, before).handled > 0)
}

/// A used latch wakes the keyboard through the bus, as a key press after Shift does; that wake drops no graphics and
/// gives nothing back.
fn latched(app: &mut UniquePtr<QGuiApplication>, rig: &Rig, bus: &Bus) -> Outcome {
    let before = Counts::now(rig);
    bus.publish(&LatchesUsed).map_err(|e| e.to_string())?;
    wait(app, "the used latch's wake", || {
        Counts::since(rig, before).handled > 0
    })?;
    ticks(app, QUIET);
    match Counts::since(rig, before) {
        Counts {
            relooks: 0,
            calls: 0,
            freed: 0,
            ..
        } => Ok(()),
        more => Err(format!(
            "a used latch ran the redraw steps {} times; {} windows released, {} give-backs ran",
            more.relooks, more.freed, more.calls
        )),
    }
}

/// The clipboard panel opens and closes: nothing goes back for a quiet check, then its wait gives back once with
/// released windows, and runs no redraw steps.
fn closed(app: &mut UniquePtr<QGuiApplication>, rig: &Rig, bus: &Bus) -> Outcome {
    let send = |open: bool| bus.publish(&ClipPanel { open }).map_err(|e| e.to_string());
    let drawn = drawing().0;
    send(true)?;
    bus.publish(&ClipView::new(empty()))
        .map_err(|e| e.to_string())?;
    wait(app, "the clipboard panel's first frame", || {
        drawing().0 > drawn
    })?;
    let before = Counts::now(rig);
    send(false)?;
    ticks(app, QUIET);
    if Counts::since(rig, before).calls > 0 {
        return Err("the panel's memory went back before its wait ended".into());
    }
    wait(app, "the panel's give-back", || {
        let more = Counts::since(rig, before);
        more.calls > 0 && more.freed > 0
    })?;
    ticks(app, QUIET);
    match Counts::since(rig, before) {
        Counts {
            calls: 1,
            relooks: 0,
            ..
        } => Ok(()),
        more => Err(format!(
            "the panel's close gave back {} times and ran the redraw steps {} times, where one give-back was due",
            more.calls, more.relooks
        )),
    }
}

/// An empty history's one page, which asks for a copy.
fn empty() -> ClipPage {
    ClipPage {
        round: 1,
        rows: Vec::new(),
        highlight: None,
        filter: Filter::All,
        search: Redacted::new(String::new()),
        caret: Redacted::new(0),
        pages: Pages { at: 0, count: 1 },
        ticked: 0,
        unpin: false,
        preview: None,
        confirm: None,
        unpinned: 0,
        room: None,
        cap: 0,
        note: None,
        kept_days: 0,
        empty: true,
    }
}
