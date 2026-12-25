//! Adapters for the ports a system cannot fill yet (P15): each gives its port's own unavailable or empty answer, never
//! panics and logs nothing, so the app boots where a feature is not built and Settings and the keys say it is off.

mod input;
mod snip;
mod store;
mod text;
mod ui;
mod voice;

pub use input::{NoInjector, NoLayouts, NoPointerHook, NoPower, NoScroll, NoShortcuts};
pub use snip::{NoFileAsk, NoFreeze, NoMediaOpen, NoRecorder, NoSnipFolder};
pub use store::{NoBoxes, NoCalendar, NoPictures, NoPlaces};
pub use text::{
    NoClipboard, NoClipboardWriter, NoFieldWatch, NoFolderReveal, NoPacks, NoSelection, NoWebLink,
};
pub use ui::{
    NoAlert, NoApps, NoBackdrop, NoEsc, NoHidden, NoInstance, NoLook, NoMemory, NoReveal,
    NoScreens, NoSignIn, NoSpeaker, NoTaskButton, NoTray, NoWindowGuard,
};
pub use voice::{NoCloud, NoModels, NoNews, NoSession, NoSpeech};

/// The code an absent port refuses with where its error carries one: `kx_ipc::NOT_BUILT`, as the ports' signed code.
pub const NOT_BUILT: i32 = kx_ipc::NOT_BUILT.cast_signed();

#[cfg(test)]
mod tests;
