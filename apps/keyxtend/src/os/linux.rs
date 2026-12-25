//! `Os` on Linux: the session read at start, Qt through X11, and the Linux adapter's ports where it has them; each
//! other provider is named absent until its hands-on check here, and filling one replaces its line.

mod snip;

use super::{Os, unix};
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
use kx_platform::cloud::WorkerCloud;
use kx_platform::models::WorkerModels;
use kx_platform::news::WorkerNews;
use kx_platform::pictures::WorkerPictures;
use kx_platform::ships::{Ships, ShipsError};
use kx_platform::speech::{Assets, WorkerSpeech};
use kx_platform::ui::{
    Backdrop, EscWatch, Hidden, Instance, Memory, OpenApps, QtVars, Reveal, Screens, SignIn,
    Speaker, SystemLook, TaskButton, Tray, WindowGuard,
};
use kx_platform_linux::LinuxPlatform;
use kx_platform_linux::away::LinuxAway;
use kx_platform_linux::clip::{
    self, LinuxClipboard, LinuxClipboardWriter, WaylandClipboard, WaylandClipboardWriter,
};
use kx_platform_linux::crash;
use kx_platform_linux::disk::LinuxDiskRoom;
use kx_platform_linux::field::LinuxFieldWatch;
use kx_platform_linux::inject::{EisInjector, X11Injector};
use kx_platform_linux::keyguard::LinuxKeyGuard;
use kx_platform_linux::layouts::LinuxLayouts;
use kx_platform_linux::look::LinuxLook;
use kx_platform_linux::memory::LinuxMemory;
use kx_platform_linux::open::{LinuxFolderReveal, LinuxReveal, LinuxWebLink};
use kx_platform_linux::places::{LinuxHost, LinuxPlaces};
use kx_platform_linux::pointer::LinuxPointerHook;
use kx_platform_linux::power::LinuxPower;
use kx_platform_linux::scroll::LinuxScroll;
use kx_platform_linux::selection::LinuxSelectionWatch;
use kx_platform_linux::shortcuts::LinuxShortcuts;
use kx_platform_linux::signin::LinuxSignIn;
use kx_platform_linux::sound::LinuxSpeaker;
use kx_platform_linux::tray::LinuxTray;
use kx_platform_linux::voice::{LinuxDisk, LinuxHardware};
use kx_platform_linux::x11::{X11Guard, X11Screens, X11TaskButton};
use kx_platform_linux::{Desktop, Server, Session};
use kx_platform_unix::calendar::UnixCalendar;
use kx_platform_unix::packs::{UnixPackDisk, UnixWordPacks};
use kx_platform_unix::worker::UnixSpawner;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

impl Os for LinuxPlatform {
    /// The folders, and the session when it has a display; a command for the running copy needs only the runtime
    /// folder, so a missing session stops a copy only in `can_run`.
    fn open() -> Result<Self, BootError> {
        let platform = Self::new()?;
        Ok(match Session::read() {
            Ok(session) => platform.in_session(session),
            Err(_) => platform,
        })
    }

    fn can_run(&self) -> Result<(), BootError> {
        Session::read()?;
        Ok(())
    }

    fn ships() -> Result<Ships, ShipsError> {
        kx_platform_linux::ships()
    }

    fn private_crashes() -> io::Result<()> {
        crash::keep_private()
    }

    fn qt_vars() -> QtVars {
        kx_platform_linux::qt::qt_vars()
    }

    fn tells_leave() -> bool {
        Session::read().map_or(true, Session::tells_leave)
    }

    fn kit(&self) -> &dyn Kit {
        self
    }

    fn injector(&self) -> Arc<dyn InputInjector> {
        match typing(self) {
            (Server::X11, _) => Arc::new(X11Injector::new()),
            (Server::Wayland, desktop) => Arc::new(EisInjector::new(self.wayland(desktop))),
        }
    }

    fn layouts(&self) -> Arc<dyn LayoutSource> {
        match typing(self) {
            (Server::X11, desktop) => Arc::new(LinuxLayouts::new(desktop)),
            (Server::Wayland, desktop) => self.wayland(desktop).layouts(),
        }
    }

    fn pointer_hook(&self) -> Arc<dyn PointerHook> {
        Arc::new(LinuxPointerHook::new(self.clock()))
    }

    #[cfg(feature = "gate-input")]
    fn sim_pointer_hook(&self) -> Arc<dyn PointerHook> {
        Arc::new(absent::NoPointerHook)
    }

    fn scroll_target(&self) -> Arc<dyn ScrollTarget> {
        let entries = self.entries();
        match typing(self) {
            (Server::X11, _) => Arc::new(LinuxScroll::x11(entries)),
            (Server::Wayland, desktop) => {
                Arc::new(LinuxScroll::wayland(entries, self.wayland(desktop)))
            }
        }
    }

    fn shortcuts(&self) -> Arc<dyn Shortcuts> {
        match typing(self) {
            (Server::X11, desktop) => Arc::new(LinuxShortcuts::new(desktop)),
            (Server::Wayland, desktop) => {
                Arc::new(LinuxShortcuts::wayland(desktop, self.wayland(desktop)))
            }
        }
    }

    fn power_dialog(&self) -> Arc<dyn PowerDialog> {
        Arc::new(LinuxPower::new(typing(self).1))
    }

    fn field_watch(&self) -> Arc<dyn FieldWatch> {
        Arc::new(LinuxFieldWatch)
    }

    fn word_packs(&self, dirs: Vec<PathBuf>) -> Arc<dyn WordPacks> {
        Arc::new(UnixWordPacks::new(UnixPackDisk, dirs))
    }

    /// Wayland's data control where the compositor offers it (ADR-0098), else X11's selection.
    fn clipboard(&self) -> Arc<dyn Clipboard> {
        if data_control(self) {
            Arc::new(WaylandClipboard)
        } else {
            Arc::new(LinuxClipboard::new(typing(self).0))
        }
    }

    fn clipboard_writer(&self) -> Arc<dyn ClipboardWriter> {
        if data_control(self) {
            Arc::new(WaylandClipboardWriter::default())
        } else {
            Arc::new(LinuxClipboardWriter::default())
        }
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
        Arc::new(LinuxPlaces::new(
            LinuxHost,
            self.dirs().data_dir().path().to_path_buf(),
        ))
    }

    fn selection_watch(&self) -> Arc<dyn SelectionWatch> {
        Arc::new(LinuxSelectionWatch::new(typing(self).0))
    }

    fn web_link(&self) -> Arc<dyn WebLink> {
        Arc::new(LinuxWebLink::default())
    }

    fn folder_reveal(&self) -> Arc<dyn FolderReveal> {
        Arc::new(LinuxFolderReveal::default())
    }

    /// Dictation by the worker's engine on the processor alone (ADR-0101).
    fn speech(&self, assets: Assets) -> Arc<dyn Speech> {
        let hardware = Arc::new(LinuxHardware::new());
        Arc::new(WorkerSpeech::new(
            worker(self),
            self.clock(),
            assets,
            hardware,
        ))
    }

    fn cloud_speech(&self) -> Arc<dyn CloudSpeech> {
        Arc::new(WorkerCloud::new(worker(self), self.clock()))
    }

    fn model_files(&self) -> Arc<dyn ModelFiles> {
        Arc::new(WorkerModels::new(
            worker(self),
            self.clock(),
            Arc::new(LinuxDisk),
        ))
    }

    fn news(&self) -> Arc<dyn News> {
        Arc::new(WorkerNews::new(worker(self), self.clock()))
    }

    /// logind's lock flag for this session and its sleep signal, which stop a dictation.
    fn session_watch(&self) -> Arc<dyn SessionWatch> {
        Arc::new(LinuxAway::default())
    }

    fn key_guard(&self) -> Box<dyn KeyGuard> {
        Box::new(LinuxKeyGuard::new(
            self.dirs().data_dir().path().to_path_buf(),
        ))
    }

    fn disk_room(&self) -> Box<dyn DiskRoom> {
        Box::new(LinuxDiskRoom)
    }

    fn guard(&self) -> Arc<dyn WindowGuard> {
        Arc::new(X11Guard::new(self.clock(), typing(self).0, self.entries()))
    }

    fn screens(&self) -> Arc<dyn Screens> {
        Arc::new(X11Screens::new())
    }

    fn look(&self) -> Arc<dyn SystemLook> {
        Arc::new(LinuxLook::default())
    }

    fn backdrop(&self) -> Arc<dyn Backdrop> {
        Arc::new(absent::NoBackdrop)
    }

    fn tray(&self) -> Arc<dyn Tray> {
        Arc::new(LinuxTray)
    }

    fn task(&self) -> Arc<dyn TaskButton> {
        Arc::new(X11TaskButton::default())
    }

    fn memory(&self) -> Arc<dyn Memory> {
        Arc::new(LinuxMemory)
    }

    fn speaker(&self) -> Arc<dyn Speaker> {
        Arc::new(LinuxSpeaker::new(self.clock()))
    }

    fn reveal(&self) -> Arc<dyn Reveal> {
        Arc::new(LinuxReveal::default())
    }

    fn esc(&self) -> Arc<dyn EscWatch> {
        Arc::new(absent::NoEsc)
    }

    fn apps(&self) -> Arc<dyn OpenApps> {
        Arc::new(absent::NoApps)
    }

    fn sign_in(&self) -> Arc<dyn SignIn> {
        Arc::new(LinuxSignIn::current())
    }

    fn instance(&self) -> Arc<dyn Instance> {
        unix::instance()
    }

    fn hidden(&self) -> Arc<dyn Hidden> {
        Arc::new(absent::NoHidden)
    }
}

/// The worker program beside ours, started with reduced rights.
fn worker(os: &LinuxPlatform) -> UnixSpawner {
    UnixSpawner::beside(&os.dirs().exe_dir)
}

/// Whether the clipboard goes through Wayland's data control: a Wayland session whose compositor offers it.
fn data_control(os: &LinuxPlatform) -> bool {
    typing(os).0 == Server::Wayland && clip::offered()
}

/// The session's display server, which picks the guard's rules and how keys go (`XTest` on X11, the portal's EIS on
/// Wayland), and its desktop; a running copy always has one (`can_run`), and without it X11 and no desktop named.
fn typing(os: &LinuxPlatform) -> (Server, Desktop) {
    os.session()
        .map_or((Server::X11, Desktop::Other), |s| (s.server, s.desktop))
}
