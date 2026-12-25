//! The Settings window's own taskbar button on hidden windows of the test: its window's store holds the group, the
//! name, the icon and what a pin runs, and nothing once let go. The other windows keep the style that gives them none.

use kx_platform::ui::{TaskButton, TrayImage, UiError};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand,
    PKEY_AppUserModel_RelaunchDisplayNameResource, PKEY_AppUserModel_RelaunchIconResource,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::core::BSTR;

use super::super::{KEPT, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW};
use super::Hidden;
use crate::task::WinTaskButton;

/// The group's app ID, the pinned command, its name and its icon.
const KEYS: [PROPERTYKEY; 4] = [
    PKEY_AppUserModel_ID,
    PKEY_AppUserModel_RelaunchCommand,
    PKEY_AppUserModel_RelaunchDisplayNameResource,
    PKEY_AppUserModel_RelaunchIconResource,
];

/// What the store of `window` holds under `KEYS`, as text; empty where it holds nothing.
fn held(window: &Hidden) -> [String; 4] {
    // SAFETY: the test's own live window; the wrapper lets the store go.
    let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(window.0) }.unwrap();
    KEYS.map(|key| {
        // SAFETY: a key of our own and a value the wrapper frees.
        let value = unsafe { store.GetValue(&raw const key) }.unwrap();
        let text = (!value.is_empty()).then(|| BSTR::try_from(&value).unwrap());
        text.unwrap_or_default().to_string()
    })
}

#[test]
fn the_settings_window_holds_a_group_name_icon_and_command_until_it_is_let_go() {
    let title = "KeyXtend test: button";
    let (settings, other) = (Hidden::new(title), Hidden::new("KeyXtend test: no button"));
    let (button, icon) = (
        WinTaskButton::new("KeyXtendTest"),
        TrayImage::new(1, 1, vec![0; 4]).unwrap(),
    );
    assert_eq!(button.dress(title, &icon), Ok(()));
    let exe = std::env::current_exe().unwrap();
    let exe = exe.to_str().unwrap();
    let want = [
        "KeyXtendTest.Settings".to_owned(),
        format!("\"{exe}\" --settings"),
        title.to_owned(),
        format!("{exe},-2"),
    ];
    assert_eq!(held(&settings), want);
    assert_eq!(held(&other), [const { String::new() }; 4]);
    button.undress(title);
    assert_eq!(held(&settings), [const { String::new() }; 4]);
    button.undress("KeyXtend test: none");
    let none = button.dress("KeyXtend test: none", &icon);
    assert_eq!(none, Err(UiError::NoWindow));
}

#[test]
fn every_guarded_window_keeps_the_style_with_no_taskbar_button() {
    assert_eq!(KEPT & WS_EX_TOOLWINDOW, WS_EX_TOOLWINDOW);
    assert_eq!(KEPT & WS_EX_APPWINDOW, 0);
}
