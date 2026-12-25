//! Qt on the main thread: its environment, hardened and pinned before any other thread starts, then the app object,
//! the shared graphics device with the root QML, and the event loop, run again each time the windows are made again.

use cxx_qt_lib::QGuiApplication;
use keyxtend::nostart::End;
use keyxtend::os::{Os, OsPlatform};
use kx_ui::{
    After, Cleared, FrameLog, Pick, Shell, Still, UiSettings, harden_qt, pin_adapter, pin_cache,
    pin_drawing, pin_gc, pin_software, pin_timing, pin_vars,
};
use std::path::Path;

/// What preparing Qt's environment did, told once the log is open; only `prepare` makes one, so Qt never starts
/// unprepared.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Each flag is one part of Qt's environment that was set or not, told on its own line."
)]
pub struct Prepared {
    /// The `[ui]` settings it used.
    ui: UiSettings,
    /// The Qt variables the harden cleared, and those it could not.
    cleared: Cleared,
    /// The caller picked Qt's platform itself.
    theirs: bool,
    /// The system's own Qt variables were set.
    system: bool,
    /// The graphics adapter found, and whether it was pinned.
    adapter: Option<(u32, bool)>,
    /// Drawing without the graphics card was set, when the settings ask for it.
    software: bool,
    /// The drawing variables were set.
    drawing: bool,
    /// Each garbage collection runs whole.
    whole_gc: bool,
    /// Qt reads and writes no compiled QML on disk.
    cache: bool,
    /// The frame timing and buffer pool were set.
    timing: bool,
}

/// Prepares Qt's environment from the `[ui]` settings `ui`, with plugins and QML modules only from `pinned` when
/// given and drawing on the adapter `pick` finds, or on none when `ui` says so. Call it while this thread is the only
/// one, as the environment it writes has no lock on Linux.
pub fn prepare(pinned: Option<&Path>, pick: Pick, ui: UiSettings) -> Prepared {
    let system = OsPlatform::qt_vars();
    let cleared = harden_qt(pinned);
    Prepared {
        cleared,
        theirs: system.theirs,
        system: pin_vars(&system.vars),
        adapter: pinned_adapter(&ui, pick),
        software: pin_software(&ui),
        drawing: pin_drawing(),
        whole_gc: pin_gc(),
        cache: pin_cache(),
        timing: pin_timing(&ui),
        ui,
    }
}

/// Pins the adapter `pick` finds and says whether it took; `None` when there is none or `ui` draws without one.
fn pinned_adapter(ui: &UiSettings, pick: Pick) -> Option<(u32, bool)> {
    let index = if ui.software_drawing { None } else { pick() };
    index.map(|index| (index, pin_adapter(index)))
}

/// Loads the root QML and runs Qt's loop in the `prepared` environment until the UI ends; `stop` runs after the loop,
/// while Qt's objects still live. It says how the app ended, never up when the windows did not load. With `pinned`, Qt
/// loads QML modules only from that folder; a device rebuild draws on the adapter `pick` finds, and each press's and
/// frame's times are logged when the settings say so.
pub fn run(prepared: &Prepared, pinned: Option<&Path>, pick: Pick, stop: impl FnOnce()) -> End {
    prepared.tell();
    let mut app = QGuiApplication::new();
    let frames = prepared.ui.frame_log.then(log_frames).flatten();
    let gone = prepared
        .ui
        .tip_ms
        .saturating_add(prepared.ui.pointer_gone_ms);
    let still = (!OsPlatform::tells_leave()).then(|| Still::after(gone));
    let mut shell = Shell::open(pinned, pick);
    let exec = || app.as_mut().map(QGuiApplication::exec);
    let end = shell.as_mut().map_or(End::Never, |s| looped(exec, s));
    stop();
    drop(shell);
    drop((frames, still));
    drop(app);
    end
}

/// What runs after each end of Qt's loop; the app's is the shell.
trait Rebuild {
    /// Makes the windows again, waits for the next try, or says the app ends.
    fn rebuilt(&mut self) -> After;
}

impl Rebuild for Shell {
    fn rebuilt(&mut self) -> After {
        Shell::rebuilt(self)
    }
}

/// Runs Qt's loop with `exec` until it ends with nothing to rebuild or wait for: well at code 0, failed at another code
/// or when the windows could not be made again, and never up with no app object.
fn looped(mut exec: impl FnMut() -> Option<i32>, shell: &mut impl Rebuild) -> End {
    loop {
        let Some(code) = exec() else {
            return End::Never;
        };
        match shell.rebuilt() {
            After::Again | After::Wait => {}
            After::End if code == 0 => return End::Well,
            After::End | After::Failed => return End::Failed,
        }
    }
}

impl Prepared {
    /// Logs what preparing did: a warning for each part not set, and the timing it set.
    fn tell(&self) {
        cleared(self.cleared);
        if self.theirs {
            tracing::warn!(
                "Qt's platform was set by the caller, so our windows may not stay on top"
            );
        }
        if !self.system {
            tracing::warn!(
                "the system's Qt variables could not be set, so Qt picks its own platform"
            );
        }
        if self.ui.software_drawing {
            software(self.software);
        } else {
            adapter(self.adapter);
        }
        if !self.drawing {
            tracing::warn!(
                "Qt's drawing variables could not be set, so each window draws as Qt picks"
            );
        }
        if !self.whole_gc {
            tracing::warn!(
                "Qt's garbage collection variable could not be set, so it runs step by step"
            );
        }
        if !self.cache {
            tracing::warn!(
                "Qt's QML cache variable could not be set, so it may take compiled QML from the user's folder"
            );
        }
        if !self.timing {
            tracing::warn!(
                "Qt's frame timing or buffer pool could not be set, so some of it stays Qt's own"
            );
        }
        timing(&self.ui, self.whole_gc);
    }
}

/// Logs Qt's frame timing and buffer pool from `ui` with `whole_gc`, whether each garbage collection runs whole, so a
/// measured run says which it had.
fn timing(ui: &UiSettings, whole_gc: bool) {
    tracing::info!(
        frame_latency = ui.frame_latency,
        vblank_updates = ui.vblank_updates,
        update_idle_ms = ui.update_idle_ms,
        present_vsync = ui.present_vsync,
        press_frame = ?ui.press_frame,
        frame_log = ui.frame_log,
        buffer_pool_bytes = ui.buffer_pool_bytes,
        whole_gc,
        "Qt's frame timing and buffer pool are set"
    );
}

/// Starts the frame log, or says once why it stays off.
fn log_frames() -> Option<FrameLog> {
    let log = FrameLog::start();
    if log.is_none() {
        tracing::warn!("the frame log stays off, as Qt may draw off the GUI thread");
    }
    log
}

/// Logs what the harden did to Qt's variables `c`: how many went, and a warning when some could not.
fn cleared(c: Cleared) {
    if c.gone > 0 {
        tracing::info!(
            cleared = c.gone,
            "Qt variables were cleared before Qt started"
        );
    }
    if c.left > 0 {
        tracing::warn!(left = c.left, "some Qt variables could not be cleared");
    }
}

/// Logs that Qt draws without the graphics card, or that it still draws on it when that could not be `set`.
fn software(set: bool) {
    if set {
        tracing::info!("Qt draws without the graphics card");
    } else {
        tracing::warn!("drawing without the graphics card could not be set, so Qt draws on it");
    }
}

/// Logs the graphics adapter `pinned`: its place in the system's adapter list (DXGI's on Windows) and whether Qt draws
/// on it; with none, as on a system that pins none, Qt picks its own.
fn adapter(pinned: Option<(u32, bool)>) {
    match pinned {
        Some((index, true)) => {
            tracing::info!(
                adapter = index,
                "Qt draws on the lowest-power graphics adapter"
            );
        }
        Some((index, false)) => {
            tracing::warn!(adapter = index, "the graphics adapter could not be pinned");
        }
        None => tracing::info!(
            "Qt picks its own graphics adapter, as none was found or this system pins none"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// How often `counted` was asked.
    static ASKED: AtomicU32 = AtomicU32::new(0);

    /// A pick that finds no adapter and counts that it was asked.
    fn counted() -> Option<u32> {
        ASKED.fetch_add(1, Ordering::SeqCst);
        None
    }

    #[test]
    fn a_run_without_the_graphics_card_looks_for_no_adapter() {
        let mut ui = UiSettings::from_defaults().unwrap();
        assert!(!ui.software_drawing, "the card draws by default");
        assert_eq!(pinned_adapter(&ui, counted), None);
        assert_eq!(ASKED.load(Ordering::SeqCst), 1);
        ui.software_drawing = true;
        assert_eq!(pinned_adapter(&ui, counted), None);
        assert_eq!(ASKED.load(Ordering::SeqCst), 1, "not asked again");
    }

    /// A shell whose ends of the loop answer `afters` in turn, then `End`.
    struct Fake(Vec<After>);

    impl Rebuild for Fake {
        fn rebuilt(&mut self) -> After {
            if self.0.is_empty() {
                After::End
            } else {
                self.0.remove(0)
            }
        }
    }

    /// A loop that ends with `code` and counts its runs in `runs`.
    fn exec(code: i32, runs: &mut u32) -> impl FnMut() -> Option<i32> + '_ {
        move || {
            *runs += 1;
            Some(code)
        }
    }

    #[test]
    fn the_loop_runs_again_after_each_rebuild_then_gives_its_code() {
        let mut runs = 0;
        let end = looped(
            exec(0, &mut runs),
            &mut Fake(vec![After::Again, After::Again]),
        );
        assert_eq!((end, runs), (End::Well, 3));
    }

    #[test]
    fn a_wait_for_the_next_try_runs_the_loop_again() {
        let mut runs = 0;
        let waits = vec![After::Wait, After::Wait, After::Again];
        let end = looped(exec(0, &mut runs), &mut Fake(waits));
        assert_eq!((end, runs), (End::Well, 4));
    }

    #[test]
    fn windows_that_cannot_be_made_again_end_the_app_with_a_failure() {
        let mut runs = 0;
        let end = looped(
            exec(0, &mut runs),
            &mut Fake(vec![After::Again, After::Failed]),
        );
        assert_eq!((end, runs), (End::Failed, 2));
    }

    #[test]
    fn a_loop_that_ends_with_another_code_failed_but_was_up() {
        let mut runs = 0;
        let end = looped(exec(1, &mut runs), &mut Fake(vec![]));
        assert_eq!((end, runs), (End::Failed, 1));
    }

    #[test]
    fn no_app_object_runs_no_loop_and_the_app_never_came_up() {
        let end = looped(|| None, &mut Fake(vec![After::Again]));
        assert_eq!(end, End::Never);
    }
}
