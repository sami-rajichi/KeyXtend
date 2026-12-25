//! What the app needs from the system's adapter (P15): `Os` lists every provider the boot uses, which each system names
//! (`kx_platform::absent` where it has none yet), and the steps only some systems take. The app runs on `OsPlatform`,
//! the adapter of the system it is built for, so the boot is one for every system.

mod kit;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use kit::NoKit;

use crate::boot::BootError;
use crate::snip::Kit;
use kx_crypto::{DiskRoom, KeyGuard};
use kx_module_api::ports::{
    Boxes, Calendar, Clipboard, ClipboardWriter, CloudSpeech, FieldWatch, FolderReveal,
    InputInjector, LayoutSource, ModelFiles, News, Pictures, Places, PointerHook, PowerDialog,
    ScrollTarget, SelectionWatch, SessionWatch, Shortcuts, Speech, WebLink, WordPacks,
};
use kx_platform::Platform;
use kx_platform::absent::NoAlert;
use kx_platform::ships::{Ships, ShipsError};
use kx_platform::speech::Assets;
use kx_platform::ui::{
    Alert, Backdrop, EscWatch, Hidden, Instance, Memory, OpenApps, QtVars, Reveal, Screens, SignIn,
    Speaker, SystemLook, TaskButton, Tray, WindowGuard,
};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

/// The Windows adapter.
#[cfg(windows)]
pub type OsPlatform = kx_platform_windows::WindowsPlatform;
/// The Linux adapter.
#[cfg(target_os = "linux")]
pub type OsPlatform = kx_platform_linux::LinuxPlatform;
/// The macOS adapter.
#[cfg(target_os = "macos")]
pub type OsPlatform = kx_platform_macos::MacPlatform;

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
compile_error!("KeyXtend builds for Windows, Linux and macOS only.");

/// What this copy may do beyond a plain program, as the system's adapter tells.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Powers {
    /// The system gives no copy more than another, as Linux and macOS.
    Same,
    /// Full powers: Windows' uiAccess, so the keyboard stays above the Start menu and types into apps run as
    /// administrator.
    Full,
    /// The simple way: the system could give this copy full powers, but it runs without them.
    Simple,
}

/// A system's adapter as the boot uses it; each system names every provider, so the compiler lists what one lacks.
pub trait Os: Platform + Sized + 'static {
    /// The adapter, which reads the clock and the folders once.
    ///
    /// # Errors
    /// When the system refuses the clock or a folder.
    fn open() -> Result<Self, BootError>;

    /// The modules this system offers.
    ///
    /// # Errors
    /// When the system's table is refused; each adapter's test proves it reads.
    fn ships() -> Result<Ships, ShipsError>;

    /// Keeps the app's memory, with what a person typed, out of the system's crash reports; only
    /// Windows has this step yet.
    ///
    /// # Errors
    /// When the system refuses.
    fn private_crashes() -> io::Result<()> {
        Ok(())
    }

    /// Limits where libraries load from, in a pinned build; nothing elsewhere.
    ///
    /// # Errors
    /// When the system refuses.
    fn pin_dlls() -> Result<(), BootError> {
        Ok(())
    }

    /// The mark of a pinned build, for the log; the program file holds it, so an installer can tell.
    #[must_use]
    fn pins() -> Option<&'static str> {
        None
    }

    /// Lets go of anything the mouse hook holds, for the panic hook; it never panics.
    fn release_now() {}

    /// The graphics adapter Qt draws on, as its place in the system's list; none lets Qt pick.
    #[must_use]
    fn gpu() -> Option<u32> {
        None
    }

    /// The system's own message window, for a start that cannot come up (ADR-0122); it needs no adapter that opened.
    /// Only Windows has one yet.
    #[must_use]
    fn alert() -> &'static dyn Alert {
        &NoAlert
    }

    /// What this process may do beyond a plain program, for the log and the simple way's note: Windows tells uiAccess,
    /// and a system that gives no such powers says `Same`.
    #[must_use]
    fn powers() -> Powers {
        Powers::Same
    }

    /// Checks that this copy, now the running one, can show its windows; a command handed to a running copy needs
    /// no such check.
    ///
    /// # Errors
    /// When the system has no session to draw in.
    fn can_run(&self) -> Result<(), BootError> {
        Ok(())
    }

    /// The variables Qt needs on this system, as Linux's X11 platform (ADR-0074) or macOS' to stay behind the app in
    /// front; read before Qt's harden clears them, so a caller's own pick stays. None on Windows.
    #[must_use]
    fn qt_vars() -> QtVars {
        QtVars::default()
    }

    /// False where the system may never tell a window that the pointer left it, as Wayland for our X11 windows.
    #[must_use]
    fn tells_leave() -> bool {
        true
    }

    /// Makes Snip's ports.
    fn kit(&self) -> &dyn Kit;

    /// Types into the app in front.
    fn injector(&self) -> Arc<dyn InputInjector>;

    /// Reads the keyboard layouts.
    fn layouts(&self) -> Arc<dyn LayoutSource>;

    /// The mouse hook on the hand's input.
    fn pointer_hook(&self) -> Arc<dyn PointerHook>;

    /// The mouse hook on the gate tool's input; only the gate-only build has it.
    #[cfg(feature = "gate-input")]
    fn sim_pointer_hook(&self) -> Arc<dyn PointerHook>;

    /// Scrolls what the user pointed at.
    fn scroll_target(&self) -> Arc<dyn ScrollTarget>;

    /// Sends the system's shortcuts.
    fn shortcuts(&self) -> Arc<dyn Shortcuts>;

    /// Opens the system's power dialog.
    fn power_dialog(&self) -> Arc<dyn PowerDialog>;

    /// Watches the focused box.
    fn field_watch(&self) -> Arc<dyn FieldWatch>;

    /// The word packs in `dirs`, the first folder first.
    fn word_packs(&self, dirs: Vec<PathBuf>) -> Arc<dyn WordPacks>;

    /// Watches copies and checks copied files.
    fn clipboard(&self) -> Arc<dyn Clipboard>;

    /// Sets the clipboard.
    fn clipboard_writer(&self) -> Arc<dyn ClipboardWriter>;

    /// Draws pictures in the worker.
    fn pictures(&self) -> Arc<dyn Pictures>;

    /// The local day and time.
    fn calendar(&self) -> Arc<dyn Calendar>;

    /// Seals and opens Quick-fill's backup boxes in the worker.
    fn boxes(&self) -> Arc<dyn Boxes>;

    /// The folders and drives the backup boxes go to.
    fn places(&self) -> Arc<dyn Places>;

    /// Watches the focused box's selection.
    fn selection_watch(&self) -> Arc<dyn SelectionWatch>;

    /// Opens a link in the user's browser.
    fn web_link(&self) -> Arc<dyn WebLink>;

    /// Shows the voice models folder in the file manager.
    fn folder_reveal(&self) -> Arc<dyn FolderReveal>;

    /// Speech by the worker, with the shipped voice files `assets`.
    fn speech(&self, assets: Assets) -> Arc<dyn Speech>;

    /// Cloud speech by the worker.
    fn cloud_speech(&self) -> Arc<dyn CloudSpeech>;

    /// The voice model files and their downloads.
    fn model_files(&self) -> Arc<dyn ModelFiles>;

    /// Reads which version is the newest, in the worker.
    fn news(&self) -> Arc<dyn News>;

    /// Tells a lock or a sleep.
    fn session_watch(&self) -> Arc<dyn SessionWatch>;

    /// Guards the sealed stores' data keys.
    fn key_guard(&self) -> Box<dyn KeyGuard>;

    /// The free room and name of a sealed shelf's drive.
    fn disk_room(&self) -> Box<dyn DiskRoom>;

    /// Keeps our windows from taking the focus.
    fn guard(&self) -> Arc<dyn WindowGuard>;

    /// The screens and the pointer.
    fn screens(&self) -> Arc<dyn Screens>;

    /// The system look and display language.
    fn look(&self) -> Arc<dyn SystemLook>;

    /// The material behind a window.
    fn backdrop(&self) -> Arc<dyn Backdrop>;

    /// The tray icon.
    fn tray(&self) -> Arc<dyn Tray>;

    /// The Settings window's own button in the taskbar.
    fn task(&self) -> Arc<dyn TaskButton>;

    /// Gives the heaps' free pages back after a look change.
    fn memory(&self) -> Arc<dyn Memory>;

    /// Plays the UI's sounds.
    fn speaker(&self) -> Arc<dyn Speaker>;

    /// Shows a folder in the file manager.
    fn reveal(&self) -> Arc<dyn Reveal>;

    /// Hears the hand's Esc while Snip's screens show.
    fn esc(&self) -> Arc<dyn EscWatch>;

    /// The apps open now.
    fn apps(&self) -> Arc<dyn OpenApps>;

    /// Tells and sets the system's start at sign-in.
    fn sign_in(&self) -> Arc<dyn SignIn>;

    /// Keeps one running copy per user session.
    fn instance(&self) -> Arc<dyn Instance>;

    /// Finds a run whose saves would be hidden.
    fn hidden(&self) -> Arc<dyn Hidden>;
}

#[cfg(test)]
mod tests;
