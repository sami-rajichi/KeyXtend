//! The Windows side of the Settings button: the properties go into the window's own store, as the shell reads them.

use kx_platform::ui::{TaskButton, TrayImage, UiError};
use windows::Win32::Foundation::{HWND, PROPERTYKEY};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand,
    PKEY_AppUserModel_RelaunchDisplayNameResource, PKEY_AppUserModel_RelaunchIconResource,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::SHStrDupW;
use windows::core::HSTRING;

use super::Button;
use crate::window::{is_ours, title, top_level};
use crate::{failed, refused};

/// The properties set, the app ID first, as the others belong to it.
const KEYS: [PROPERTYKEY; 4] = [
    PKEY_AppUserModel_ID,
    PKEY_AppUserModel_RelaunchCommand,
    PKEY_AppUserModel_RelaunchDisplayNameResource,
    PKEY_AppUserModel_RelaunchIconResource,
];

/// The taskbar button of app `app`'s Settings window.
#[derive(Clone, Debug)]
pub struct WinTaskButton {
    app: String,
}

impl WinTaskButton {
    /// The button of app `app`, whose name starts the group's app ID.
    #[must_use]
    pub fn new(app: &str) -> Self {
        Self {
            app: app.to_owned(),
        }
    }
}

impl TaskButton for WinTaskButton {
    fn dress(&self, title: &str, _: &TrayImage) -> Result<(), UiError> {
        let exe = std::env::current_exe().map_err(|_| failed())?;
        let button = Button::of(&self.app, &exe, title).ok_or_else(failed)?;
        let store = store(named(title).ok_or(UiError::NoWindow)?)?;
        let values = [&button.id, &button.command, &button.name, &button.icon];
        for (key, value) in KEYS.iter().zip(values) {
            put(&store, key, &text(value)?)?;
        }
        Ok(())
    }

    fn undress(&self, title: &str) {
        let Some(store) = named(title).and_then(|w| store(w).ok()) else {
            return;
        };
        for key in KEYS.iter().rev() {
            // An empty value removes the property; a refusal leaves it on a window that no longer shows.
            let _ = put(&store, key, &PROPVARIANT::default());
        }
    }
}

/// Our top-level window titled `title_is`, shown or not.
fn named(title_is: &str) -> Option<HWND> {
    let ours = |w: &HWND| is_ours(*w) && title(*w) == title_is;
    top_level().into_iter().find(ours)
}

/// The property store of our window `hwnd`.
#[allow(
    unsafe_code,
    reason = "Asks the shell for our own window's properties."
)]
fn store(hwnd: HWND) -> Result<IPropertyStore, UiError> {
    // SAFETY: one of our live windows; the shell gives a counted reference, which the wrapper lets go.
    unsafe { SHGetPropertyStoreForWindow(hwnd) }.map_err(|e| refused(&e))
}

/// Sets property `key` to `value`.
#[allow(unsafe_code, reason = "Sets a property of our own window.")]
fn put(store: &IPropertyStore, key: &PROPERTYKEY, value: &PROPVARIANT) -> Result<(), UiError> {
    // SAFETY: both pointers outlive the call, and the store copies the value.
    unsafe { store.SetValue(key, value) }.map_err(|e| refused(&e))
}

/// `text` as the property value the shell reads, a wide string of its own.
#[allow(unsafe_code, reason = "Copies a text into COM's memory.")]
fn text(text: &str) -> Result<PROPVARIANT, UiError> {
    // SAFETY: the text ends with a null and outlives the call, which copies it.
    let owned = unsafe { SHStrDupW(&HSTRING::from(text)) }.map_err(|e| refused(&e))?;
    let held = PROPVARIANT_0_0 {
        vt: VT_LPWSTR,
        Anonymous: PROPVARIANT_0_0_0 { pwszVal: owned },
        ..PROPVARIANT_0_0::default()
    };
    // Dropping the value frees the copy.
    Ok(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(held),
        },
    })
}
