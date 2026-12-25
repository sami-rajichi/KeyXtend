//! A deterministic fake platform for tests: a clock that moves only when told, given folders, and recording fakes of
//! the platform's ports, from input, layouts and the UI to the clipboard, the sealed shelf, pictures, the calendar, the
//! backup box and its places, speech and cloud speech, Snip's screens, recorder, dialogs and folder, model files, the
//! new-version look, the folder reveal, the session, the Esc watch, the open apps, the start at sign-in, the
//! alert and seeded randomness. Only tests, tools and test-only crates use it.

#![forbid(unsafe_code)]

mod alert;
mod apps;
mod boxes;
mod calendar;
mod clip;
mod clock;
mod cloud;
mod esc;
mod field;
mod folder;
mod hidden;
mod input;
mod instance;
mod layout;
mod layout_file;
mod layouts;
mod link;
mod look;
mod memory;
mod models;
mod news;
mod packs;
mod pictures;
mod places;
mod pointer;
mod power;
mod random;
mod reveal;
mod scroll;
mod sealed;
mod selection;
mod session;
mod shelf;
mod shortcut;
mod signin;
mod snip;
mod sound;
mod speech;
mod task;
mod tray;
mod ui;

pub use alert::FakeAlert;
pub use apps::FakeOpenApps;
pub use boxes::{BoxCall, FakeBoxes};
pub use calendar::{FakeCalendar, PARIS};
pub use clip::{FakeClipboard, FakeClipboardWriter, WriteKind};
pub use clock::FakeClock;
pub use cloud::suite as cloud_suite;
pub use cloud::{CloudAnswer, CloudCalls, CloudLog, CloudState, CloudTestLog, FakeCloud};
pub use esc::FakeEscWatch;
pub use field::FakeFieldWatch;
pub use folder::FakeFolderReveal;
pub use hidden::FakeHidden;
pub use input::{FakeInjector, Stroke};
pub use instance::FakeInstance;
pub use layout::FakeLayoutSource;
pub use layout_file::{FILE_EXT, LayoutFile, LayoutFileError, golden_dir};
pub use layouts::{Ask, FakeLayouts};
pub use link::FakeWebLink;
pub use look::{DEFAULT_LANGUAGE, FakeSystemLook};
pub use memory::FakeMemory;
pub use models::{FakeModelFiles, FetchLog, FileCall};
pub use news::FakeNews;
pub use packs::FakeWordPacks;
pub use pictures::FakePictures;
pub use places::{FakePlaces, PlaceCall};
pub use pointer::FakePointerHook;
pub use power::FakePowerDialog;
pub use random::FakeRandom;
pub use reveal::FakeReveal;
pub use scroll::{FakeScrollTarget, Turn};
pub use sealed::FakeSealedStore;
pub use selection::{FakeSelectionWatch, SelCalls};
pub use session::FakeSessionWatch;
pub use shelf::{FakeShelf, ShelfCall};
pub use shortcut::FakeShortcuts;
pub use signin::{FakeSignIn, SignInCall};
pub use snip::{
    FakeFileAsk, FakeMediaOpen, FakeRecorder, FakeScreenFreeze, FakeSnipFolder, Heard, Pick,
    RecLog, RecordCall, Seen, Stored, painted, pixel_at,
};
pub use sound::{FakeSpeaker, Prepared};
pub use speech::{FakeSpeech, NO_MODEL, RunLog, SpeechCall};
pub use task::FakeTaskButton;
pub use tray::FakeTray;
pub use ui::{FakeBackdrop, FakeScreens, FakeWindowGuard, GuardCall};

use kx_module_api::{Clock, Mono};
use kx_platform::{AppDirs, Platform};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Locks `m`, taking the value even when a panicking test poisoned it.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Waits up to `within` until `done` holds for `m`'s value, woken by `changed`, so a test never sleeps; true when it
/// does.
fn wait_for<T>(
    m: &Mutex<T>,
    changed: &Condvar,
    within: Duration,
    done: impl Fn(&T) -> bool,
) -> bool {
    let waited = changed.wait_timeout_while(lock(m), within, |value| !done(value));
    let (value, _) = waited.unwrap_or_else(PoisonError::into_inner);
    done(&value)
}

/// A `Platform` built from a `FakeClock` and folders the test names.
#[derive(Debug)]
pub struct FakePlatform {
    clock: FakeClock,
    dirs: AppDirs,
}

impl FakePlatform {
    /// A platform whose clock starts at zero and whose folders are `dirs`.
    #[must_use]
    pub fn new(dirs: AppDirs) -> Self {
        Self {
            clock: FakeClock::new(Mono::default()),
            dirs,
        }
    }

    /// A handle to the platform's clock, for the test to advance.
    #[must_use]
    pub fn clock_handle(&self) -> FakeClock {
        self.clock.clone()
    }
}

impl Platform for FakePlatform {
    fn clock(&self) -> Arc<dyn Clock> {
        Arc::new(self.clock.clone())
    }

    fn dirs(&self) -> &AppDirs {
        &self.dirs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    fn dirs() -> AppDirs {
        AppDirs {
            exe_dir: PathBuf::from("app"),
            user_dir: PathBuf::from("user"),
        }
    }

    #[test]
    fn the_clock_sees_the_time_the_test_handle_sets() {
        let platform = FakePlatform::new(dirs());
        let clock = platform.clock();
        assert_eq!(clock.now(), Mono::default());
        platform.clock_handle().advance(Duration::from_micros(30));
        assert_eq!(clock.now(), Mono::from_us(30));
        platform.clock_handle().set(Mono::from_us(9));
        assert_eq!(clock.now(), Mono::from_us(9));
    }

    #[test]
    fn the_dirs_are_the_ones_given() {
        assert_eq!(FakePlatform::new(dirs()).dirs(), &dirs());
    }

    #[test]
    fn it_works_as_a_platform_object() {
        let platform: Arc<dyn Platform> = Arc::new(FakePlatform::new(dirs()));
        assert_eq!(platform.dirs(), &dirs());
        assert_eq!(platform.clock().now(), Mono::default());
    }
}
