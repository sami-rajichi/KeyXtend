//! `Os` on macOS: the macOS adapter's ports where it has them; each other provider is named absent until its hands-on
//! check on a real Mac, and filling one replaces its line.

use super::{NoKit, Os, unix};
use crate::boot::BootError;
use crate::snip::Kit;
use kx_crypto::{DiskRoom, KeyGuard};
use kx_module_api::ports::{
    Boxes, Calendar, Clipboard, ClipboardWriter, CloudSpeech, FieldWatch, FolderReveal,
    InputInjector, LayoutSource, ModelFiles, News, Pictures, Places, PointerHook, PowerDialog,
    ScrollTarget, SelectionWatch, SessionWatch, Shortcuts, Speech, WebLink, WordPacks,
};
use kx_platform::Platform;
use kx_platform::absent;
use kx_platform::boxes::WorkerBoxes;
use kx_platform::news::WorkerNews;
use kx_platform::pictures::WorkerPictures;
use kx_platform::ships::{Ships, ShipsError};
use kx_platform::speech::Assets;
use kx_platform::ui::{
    Backdrop, EscWatch, Hidden, Instance, Memory, OpenApps, QtVars, Reveal, Screens, SignIn,
    Speaker, SystemLook, TaskButton, Tray, WindowGuard,
};
use kx_platform_macos::MacPlatform;
use kx_platform_macos::clip::{MacClipboard, MacClipboardWriter};
use kx_platform_macos::field::MacFieldWatch;
use kx_platform_macos::guard::MacGuard;
use kx_platform_macos::inject::MacInjector;
use kx_platform_macos::keyguard::MacKeyGuard;
use kx_platform_macos::layouts;
use kx_platform_macos::look::MacLook;
use kx_platform_macos::open::{MacReveal, MacWebLink};
use kx_platform_macos::places::{MacHost, MacPlaces};
use kx_platform_macos::power::MacPower;
use kx_platform_macos::screens::MacScreens;
use kx_platform_macos::scroll::MacScroll;
use kx_platform_macos::shortcuts::MacShortcuts;
use kx_platform_macos::signin::MacSignIn;
use kx_platform_macos::task::MacTaskButton;
use kx_platform_macos::tray::MacTray;
use kx_platform_macos::volumes::MacDiskRoom;
use kx_platform_unix::calendar::UnixCalendar;
use kx_platform_unix::packs::{UnixPackDisk, UnixWordPacks};
use kx_platform_unix::worker::UnixSpawner;
use std::path::PathBuf;
use std::sync::Arc;

impl Os for MacPlatform {
    fn open() -> Result<Self, BootError> {
        Ok(kx_platform_macos::open()?)
    }

    fn ships() -> Result<Ships, ShipsError> {
        kx_platform_macos::ships()
    }

    fn qt_vars() -> QtVars {
        kx_platform_macos::qt::qt_vars()
    }

    fn kit(&self) -> &dyn Kit {
        &NoKit
    }

    fn injector(&self) -> Arc<dyn InputInjector> {
        Arc::new(MacInjector::new())
    }

    fn layouts(&self) -> Arc<dyn LayoutSource> {
        layouts::source()
    }

    fn pointer_hook(&self) -> Arc<dyn PointerHook> {
        Arc::new(absent::NoPointerHook)
    }

    #[cfg(feature = "gate-input")]
    fn sim_pointer_hook(&self) -> Arc<dyn PointerHook> {
        Arc::new(absent::NoPointerHook)
    }

    fn scroll_target(&self) -> Arc<dyn ScrollTarget> {
        Arc::new(MacScroll)
    }

    fn shortcuts(&self) -> Arc<dyn Shortcuts> {
        Arc::new(MacShortcuts::new())
    }

    fn power_dialog(&self) -> Arc<dyn PowerDialog> {
        Arc::new(MacPower)
    }

    fn field_watch(&self) -> Arc<dyn FieldWatch> {
        Arc::new(MacFieldWatch)
    }

    fn word_packs(&self, dirs: Vec<PathBuf>) -> Arc<dyn WordPacks> {
        Arc::new(UnixWordPacks::new(UnixPackDisk, dirs))
    }

    fn clipboard(&self) -> Arc<dyn Clipboard> {
        Arc::new(MacClipboard::new())
    }

    fn clipboard_writer(&self) -> Arc<dyn ClipboardWriter> {
        Arc::new(MacClipboardWriter::new())
    }

    fn pictures(&self) -> Arc<dyn Pictures> {
        Arc::new(WorkerPictures::new(worker(self), self.clock()))
    }

    fn calendar(&self) -> Arc<dyn Calendar> {
        Arc::new(UnixCalendar)
    }

    fn boxes(&self) -> Arc<dyn Boxes> {
        Arc::new(WorkerBoxes::new(worker(self), self.clock()))
    }

    fn places(&self) -> Arc<dyn Places> {
        Arc::new(MacPlaces::new(
            MacHost,
            self.dirs().data_dir().path().to_path_buf(),
        ))
    }

    fn selection_watch(&self) -> Arc<dyn SelectionWatch> {
        Arc::new(absent::NoSelection)
    }

    fn web_link(&self) -> Arc<dyn WebLink> {
        Arc::new(MacWebLink)
    }

    fn folder_reveal(&self) -> Arc<dyn FolderReveal> {
        Arc::new(absent::NoFolderReveal)
    }

    fn speech(&self, _: Assets) -> Arc<dyn Speech> {
        Arc::new(absent::NoSpeech)
    }

    fn cloud_speech(&self) -> Arc<dyn CloudSpeech> {
        Arc::new(absent::NoCloud)
    }

    fn model_files(&self) -> Arc<dyn ModelFiles> {
        Arc::new(absent::NoModels)
    }

    fn news(&self) -> Arc<dyn News> {
        Arc::new(WorkerNews::new(worker(self), self.clock()))
    }

    fn session_watch(&self) -> Arc<dyn SessionWatch> {
        Arc::new(absent::NoSession)
    }

    fn key_guard(&self) -> Box<dyn KeyGuard> {
        Box::new(MacKeyGuard)
    }

    fn disk_room(&self) -> Box<dyn DiskRoom> {
        Box::new(MacDiskRoom)
    }

    fn guard(&self) -> Arc<dyn WindowGuard> {
        Arc::new(MacGuard::new())
    }

    fn screens(&self) -> Arc<dyn Screens> {
        Arc::new(MacScreens)
    }

    fn look(&self) -> Arc<dyn SystemLook> {
        Arc::new(MacLook)
    }

    fn backdrop(&self) -> Arc<dyn Backdrop> {
        Arc::new(absent::NoBackdrop)
    }

    fn tray(&self) -> Arc<dyn Tray> {
        Arc::new(MacTray)
    }

    fn task(&self) -> Arc<dyn TaskButton> {
        Arc::new(MacTaskButton)
    }

    fn memory(&self) -> Arc<dyn Memory> {
        Arc::new(absent::NoMemory)
    }

    fn speaker(&self) -> Arc<dyn Speaker> {
        Arc::new(absent::NoSpeaker)
    }

    fn reveal(&self) -> Arc<dyn Reveal> {
        Arc::new(MacReveal)
    }

    fn esc(&self) -> Arc<dyn EscWatch> {
        Arc::new(absent::NoEsc)
    }

    fn apps(&self) -> Arc<dyn OpenApps> {
        Arc::new(absent::NoApps)
    }

    fn sign_in(&self) -> Arc<dyn SignIn> {
        Arc::new(MacSignIn)
    }

    fn instance(&self) -> Arc<dyn Instance> {
        unix::instance()
    }

    fn hidden(&self) -> Arc<dyn Hidden> {
        Arc::new(absent::NoHidden)
    }
}

/// The worker program beside ours, started with a short list of variables and no other file of ours.
fn worker(os: &MacPlatform) -> UnixSpawner {
    UnixSpawner::beside(&os.dirs().exe_dir)
}
