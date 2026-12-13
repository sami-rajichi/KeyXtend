//! `Os` on Linux: the session read at start, Qt through X11, and the Linux adapter's ports where it has them; each
//! other provider is named absent until its hands-on check here, and filling one replaces its line.

use super::{NoKit, Os};
use crate::boot::BootError;
use crate::snip::Kit;
use kx_crypto::{DiskRoom, KeyGuard};
use kx_module_api::ports::{
    Boxes, Calendar, Clipboard, ClipboardWriter, CloudSpeech, FieldWatch, FolderReveal,
    InputInjector, LayoutSource, ModelFiles, Pictures, Places, PointerHook, PowerDialog,
    ScrollTarget, SelectionWatch, SessionWatch, Shortcuts, Speech, WebLink, WordPacks,
};
use kx_platform::Platform;
use kx_platform::ships::{Ships, ShipsError};
use kx_platform::speech::Assets;
use kx_platform::ui::{
    Backdrop, EscWatch, Hidden, Instance, Memory, OpenApps, QtVars, Reveal, Screens, Speaker,
    SystemLook, Tray, WindowGuard,
};
use kx_platform::{APP_DIR_NAME, absent};
use kx_platform_linux::LinuxPlatform;
use kx_platform_linux::calendar::LinuxCalendar;
use kx_platform_linux::disk::LinuxDiskRoom;
use kx_platform_linux::inject::{EisInjector, X11Injector};
use kx_platform_linux::instance::LinuxInstance;
use kx_platform_linux::keyguard::LinuxKeyGuard;
use kx_platform_linux::layouts::LinuxLayouts;
use kx_platform_linux::look::LinuxLook;
use kx_platform_linux::memory::LinuxMemory;
use kx_platform_linux::open::{LinuxFolderReveal, LinuxReveal, LinuxWebLink};
use kx_platform_linux::shortcuts::LinuxShortcuts;
use kx_platform_linux::tray::LinuxTray;
use kx_platform_linux::x11::{X11Guard, X11Screens};
use kx_platform_linux::{Desktop, Server, Session};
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

    fn qt_vars() -> QtVars {
        kx_platform_linux::qt::qt_vars()
    }

    fn kit(&self) -> &dyn Kit {
        &NoKit
    }

    fn injector(&self) -> Arc<dyn InputInjector> {
        match typing(self).0 {
            Server::X11 => Arc::new(X11Injector::new()),
            Server::Wayland => Arc::new(EisInjector::new(self.wayland())),
        }
    }

    fn layouts(&self) -> Arc<dyn LayoutSource> {
        match typing(self) {
            (Server::X11, desktop) => Arc::new(LinuxLayouts::new(desktop)),
            (Server::Wayland, desktop) => Arc::new(LinuxLayouts::wayland(desktop, self.wayland())),
        }
    }

    fn pointer_hook(&self) -> Arc<dyn PointerHook> {
        Arc::new(absent::NoPointerHook)
    }

    #[cfg(feature = "gate-input")]
    fn sim_pointer_hook(&self) -> Arc<dyn PointerHook> {
        Arc::new(absent::NoPointerHook)
    }

    fn scroll_target(&self) -> Arc<dyn ScrollTarget> {
        Arc::new(absent::NoScroll)
    }

    fn shortcuts(&self) -> Arc<dyn Shortcuts> {
        match typing(self) {
            (Server::X11, desktop) => Arc::new(LinuxShortcuts::new(desktop)),
            (Server::Wayland, desktop) => {
                Arc::new(LinuxShortcuts::wayland(desktop, self.wayland()))
            }
        }
    }

    fn power_dialog(&self) -> Arc<dyn PowerDialog> {
        Arc::new(absent::NoPower)
    }

    fn field_watch(&self) -> Arc<dyn FieldWatch> {
        Arc::new(absent::NoFieldWatch)
    }

    fn word_packs(&self, _: Vec<PathBuf>) -> Arc<dyn WordPacks> {
        Arc::new(absent::NoPacks)
    }

    fn clipboard(&self) -> Arc<dyn Clipboard> {
        Arc::new(absent::NoClipboard)
    }

    fn clipboard_writer(&self) -> Arc<dyn ClipboardWriter> {
        Arc::new(absent::NoClipboardWriter)
    }

    fn pictures(&self) -> Arc<dyn Pictures> {
        Arc::new(absent::NoPictures)
    }

    fn calendar(&self) -> Arc<dyn Calendar> {
        Arc::new(LinuxCalendar)
    }

    fn boxes(&self) -> Arc<dyn Boxes> {
        Arc::new(absent::NoBoxes)
    }

    fn places(&self) -> Arc<dyn Places> {
        Arc::new(absent::NoPlaces)
    }

    fn selection_watch(&self) -> Arc<dyn SelectionWatch> {
        Arc::new(absent::NoSelection)
    }

    fn web_link(&self) -> Arc<dyn WebLink> {
        Arc::new(LinuxWebLink::default())
    }

    fn folder_reveal(&self) -> Arc<dyn FolderReveal> {
        Arc::new(LinuxFolderReveal::default())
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

    /// Only voice typing hears locks and sleeps, and it does not ship on Linux yet (`ships.toml`).
    fn session_watch(&self) -> Arc<dyn SessionWatch> {
        Arc::new(absent::NoSession)
    }

    fn key_guard(&self) -> Box<dyn KeyGuard> {
        Box::new(LinuxKeyGuard)
    }

    fn disk_room(&self) -> Box<dyn DiskRoom> {
        Box::new(LinuxDiskRoom)
    }

    fn guard(&self) -> Arc<dyn WindowGuard> {
        Arc::new(X11Guard::new(self.clock(), typing(self).0))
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

    fn memory(&self) -> Arc<dyn Memory> {
        Arc::new(LinuxMemory)
    }

    fn speaker(&self) -> Arc<dyn Speaker> {
        Arc::new(absent::NoSpeaker)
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

    /// The lock and socket in the runtime folder; without one, a plain line on standard error, as the log is not open
    /// yet, and the copy runs unchecked.
    fn instance(&self) -> Arc<dyn Instance> {
        match LinuxInstance::new(APP_DIR_NAME) {
            Ok(instance) => Arc::new(instance),
            Err(e) => {
                eprintln!("KeyXtend: {e}");
                Arc::new(absent::NoInstance)
            }
        }
    }

    fn hidden(&self) -> Arc<dyn Hidden> {
        Arc::new(absent::NoHidden)
    }
}

/// The session's display server, which picks the guard's rules and how keys go (`XTest` on X11, the portal's EIS on
/// Wayland), and its desktop; a running copy always has one (`can_run`), and without it X11 and no desktop named.
fn typing(os: &LinuxPlatform) -> (Server, Desktop) {
    os.session()
        .map_or((Server::X11, Desktop::Other), |s| (s.server, s.desktop))
}
