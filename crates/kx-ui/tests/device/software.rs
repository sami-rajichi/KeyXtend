//! The app with `[ui] software_drawing` on (P14): Qt takes that choice only as it starts, so the test runs itself again
//! with it. Every window then draws without the graphics card: no device is made, nothing warns, the tray still gets
//! its picture, and the plate stays solid whatever `[ui] backdrop` says.

use crate::logs::Lines;
use crate::rig::{Outcome, PICK, Rig, ticker, wait};
use cxx_qt_lib::QGuiApplication;
use kx_ui::i18n::keys::WINDOW_KEYBOARD;
use kx_ui::{Backdrop, Shell, UiSettings, draw_window, drawing, drawn_by_software, icon_textures};
use std::env;
use std::process::Command;
use tracing::Level;

/// Marks the run that draws in software.
const RUN: &str = "KX_DEVICE_SOFTWARE";

/// True in the run that draws in software.
pub(crate) fn asked() -> bool {
    env::var_os(RUN).is_some()
}

/// Runs this binary again, drawing in software; its verdict is the test's.
pub(crate) fn again() -> Outcome {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let status = Command::new(exe).env(RUN, "").status();
    let status = status.map_err(|e| e.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("the software run failed: {status}"))
}

/// Starts Qt as the app does with the setting on, then checks the windows, the plate and the End.
pub(crate) fn run() -> Outcome {
    let lines = Lines::install().ok_or("a log capture was set already")?;
    let mut rig = Rig::new(lines)?;
    let on = UiSettings {
        software_drawing: true,
        backdrop: Backdrop::Mica,
        ..rig.hub.settings()
    };
    if !kx_ui::pin_drawing() || !kx_ui::pin_gc() || !kx_ui::pin_software(&on) {
        return Err("a drawing or garbage collection variable was not set".into());
    }
    rig.show(on);
    if !kx_ui::install(rig.hub.clone()) {
        return Err("a hub was installed already".into());
    }
    let mut app = QGuiApplication::new();
    let _tick = ticker()?;
    let shell = Shell::open(None, PICK).ok_or("the root QML did not load")?;
    let title = rig.hub.i18n().text(WINDOW_KEYBOARD);
    wait(&mut app, "the keyboard's first frame and the tray", || {
        !rig.face.placed().is_empty() && draw_window(&title) && !rig.tray.shown().is_empty()
    })?;
    drawn(&shell, &rig)?;
    rig.hub.end_ui();
    wait(&mut app, "the UI ending", || rig.tray.shown().is_empty())
}

/// The windows drew their icons on no device, nothing warned, and no material went behind the keyboard.
fn drawn(shell: &Shell, rig: &Rig) -> Outcome {
    let (windows, devices) = drawing();
    if !drawn_by_software() || shell.device().is_some() || windows + devices > 0 {
        return Err(format!(
            "{windows} windows draw on {devices} graphics devices"
        ));
    }
    if icon_textures().0 == 0 {
        return Err("no icon was drawn".into());
    }
    let (warned, backed) = (rig.lines.count(Level::WARN, ""), rig.backdrop.applied());
    if warned > 0 || !backed.is_empty() {
        return Err(format!("{warned} warnings, and materials at {backed:?}"));
    }
    Ok(())
}
