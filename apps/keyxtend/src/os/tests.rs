//! The boot over the absent adapters, as macOS runs today and as Linux does for each port it has not filled yet: the
//! core starts and its keys send nothing, only shipped modules get folders, Snip's absent kit offers nothing.

use super::{NoKit, Os, OsPlatform, Powers};
use crate::boot::{Boot, Services};
use crate::hidden::Run;
use crate::snip::{Kit, Ports};
use kx_crypto::{NoDiskRoom, NoKeyGuard, OsRandom};
use kx_module_api::HostOs;
use kx_module_api::ports::{InputInjector, MicSeal};
use kx_platform::ships::Ships;
use kx_platform::{AppDirs, PlainPlatform, absent, snip_dirs};
use kx_test_support::tempdir::TempDir;
use kx_ui::UiPorts;
use std::path::Path;
use std::sync::Arc;

#[cfg(all(feature = "mod-layouts", feature = "mod-keyboard"))]
mod core;
#[cfg(all(
    feature = "mod-layouts",
    feature = "mod-keyboard",
    feature = "mod-scroll",
    feature = "mod-clipboard"
))]
mod rows;

/// The core alone, as Linux and macOS offer it today.
const CORE: &str = r#"modules = ["layouts", "keyboard"]"#;

/// Every service from the absent adapters but `injector`, the sealed stores keyed by the absent guard, as `run.rs`
/// builds them.
fn services(run: &Run, data: &Path, injector: Arc<dyn InputInjector>) -> Services {
    let guard = || -> Box<dyn kx_crypto::KeyGuard> { Box::new(NoKeyGuard) };
    let shelf = |name: &str| run.shelf(data.join(name), guard, Box::new(NoDiskRoom));
    Services {
        injector,
        layouts: Arc::new(absent::NoLayouts),
        pointer: Arc::new(absent::NoPointerHook),
        scroll: Arc::new(absent::NoScroll),
        shortcuts: Arc::new(absent::NoShortcuts),
        power: Arc::new(absent::NoPower),
        field: Arc::new(absent::NoFieldWatch),
        packs: Arc::new(absent::NoPacks),
        sealed: run.store(data.join("sealed"), guard),
        clipboard: Arc::new(absent::NoClipboard),
        writer: Arc::new(absent::NoClipboardWriter),
        shelf: shelf("clip"),
        pictures: Arc::new(absent::NoPictures),
        calendar: Arc::new(absent::NoCalendar),
        vault: run.store(data.join("vault"), guard),
        random: Arc::new(OsRandom),
        boxes: Arc::new(absent::NoBoxes),
        places: Arc::new(absent::NoPlaces),
        selection: Arc::new(absent::NoSelection),
        link: Arc::new(absent::NoWebLink),
        folders: Arc::new(absent::NoFolderReveal),
        speech: Arc::new(absent::NoSpeech),
        cloud: Arc::new(absent::NoCloud),
        models: Arc::new(absent::NoModels),
        news: Arc::new(absent::NoNews),
        session: Arc::new(absent::NoSession),
        voice_shelf: shelf("voice"),
        snip: Ports::of(&NoKit, run, MicSeal::new()),
    }
}

/// Every UI port from the absent adapters.
fn ports() -> UiPorts {
    UiPorts {
        guard: Arc::new(absent::NoWindowGuard),
        screens: Arc::new(absent::NoScreens),
        look: Arc::new(absent::NoLook),
        backdrop: Arc::new(absent::NoBackdrop),
        tray: Arc::new(absent::NoTray),
        task: Arc::new(absent::NoTaskButton),
        memory: Arc::new(absent::NoMemory),
        speaker: Arc::new(absent::NoSpeaker),
        reveal: Arc::new(absent::NoReveal),
        esc: Arc::new(absent::NoEsc),
        apps: Arc::new(absent::NoApps),
        sign_in: Arc::new(absent::NoSignIn),
    }
}

/// The app over the absent adapters in `user`'s folders, typing through `injector`, offering `ships`, loaded on Linux.
fn absent_boot(user: &TempDir, ships: &Ships, injector: Arc<dyn InputInjector>) -> (Boot, AppDirs) {
    let dirs = AppDirs::of(&user.path().join("app").join("keyxtend"), user.path()).unwrap();
    let run = Run::Normal;
    let services = services(&run, dirs.data_dir().path(), injector);
    let platform = Arc::new(PlainPlatform::new(dirs.clone()));
    let boot = Boot::load(
        platform,
        services,
        ports(),
        &run,
        HostOs::Linux,
        ships,
        None,
    )
    .unwrap();
    (boot, dirs)
}

#[test]
fn only_a_shipped_clipboard_or_snip_gets_its_folder() {
    let user = TempDir::new("os-dirs").unwrap();
    let none = || Arc::new(absent::NoInjector);
    let (boot, dirs) = absent_boot(&user, &Ships::parse(CORE).unwrap(), none());
    let (clip, snips) = (
        crate::clip::folder(&dirs),
        snip_dirs(dirs.data_dir().path()).0,
    );
    assert!(!clip.exists() && !snips.exists(), "no empty folders");
    assert_eq!((boot.no_clip_dir, boot.no_snip_dir), (None, None));
    drop(boot);
    let (_boot, _) = absent_boot(&user, &Ships::every(), none());
    assert_eq!(clip.is_dir(), cfg!(feature = "mod-clipboard"));
    assert_eq!(snips.is_dir(), cfg!(feature = "mod-snip"));
}

#[test]
fn the_absent_kit_offers_no_snips_folder_even_in_a_normal_run() {
    let ports = Ports::of(&NoKit, &Run::Normal, MicSeal::new());
    assert_eq!(ports.folder.snips(), None);
    assert!(!ports.recorder.facts().video);
}

#[test]
fn the_snips_folder_is_made_once_for_its_owner() {
    let root = TempDir::new("os-owned").unwrap();
    let dir = root.path().join("snips");
    let make = NoKit.guarded();
    make(&dir).unwrap();
    assert!(dir.is_dir());
    let again = make(&dir).unwrap_err().kind();
    assert_eq!(again, std::io::ErrorKind::AlreadyExists);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "{mode:o}");
    }
}

#[test]
fn this_systems_table_reads_and_offers_the_core() {
    let ships = OsPlatform::ships().unwrap();
    let core = kx_platform::ships::CORE;
    assert!(core.iter().all(|&id| ships.offers(id)), "{ships:?}");
}

/// The kernel tells what a crash file of this very process would hold; nothing, once the step is taken.
#[cfg(target_os = "linux")]
#[test]
fn a_crash_on_linux_leaves_our_memory_out() {
    OsPlatform::private_crashes().unwrap();
    let kept = std::fs::read_to_string("/proc/self/coredump_filter").unwrap();
    assert_eq!(kept.trim().trim_matches('0'), "", "{kept}");
}

#[cfg(not(windows))]
#[test]
fn this_system_takes_no_step_of_windows_alone() {
    assert!(OsPlatform::pin_dlls().is_ok());
    OsPlatform::release_now();
    assert_eq!(OsPlatform::gpu(), None);
    assert_eq!(
        OsPlatform::powers(),
        Powers::Same,
        "no copy has more powers here"
    );
}

/// A test run has no uiAccess, so it runs the simple way, as a copy installed without full powers does.
#[cfg(windows)]
#[test]
fn a_windows_test_run_has_the_simple_way_only() {
    assert_eq!(OsPlatform::powers(), Powers::Simple);
}
