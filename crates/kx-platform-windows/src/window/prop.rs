//! The numbers the guard, the entry watch and the one running copy keep on our windows as window properties, which any
//! thread and any copy of ours may read without a message.

use kx_platform::ui::UiError;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumPropsExW, GetPropW, RemovePropW, SetPropW};
use windows::core::{BOOL, PCWSTR};

use crate::refused;

/// The number `hwnd` holds in property `name`; 0 without it, or for a gone window.
#[allow(unsafe_code, reason = "A plain window property query.")]
pub(crate) fn value(hwnd: HWND, name: PCWSTR) -> usize {
    // SAFETY: a plain query; a window without the property gives null.
    unsafe { GetPropW(hwnd, name) }.0.addr()
}

/// Stores `number`, never 0, in property `name` of `hwnd`, a window of this copy or of the running one.
///
/// # Errors
/// `Refused` when Windows says no.
#[allow(unsafe_code, reason = "Stores a number on a window of ours.")]
pub(crate) fn put(hwnd: HWND, name: PCWSTR, number: usize) -> Result<(), UiError> {
    let mark = HANDLE(std::ptr::without_provenance_mut(number));
    // SAFETY: Windows keeps the number as it is and copies the name; a gone window gives an error. `clear`, or
    // `clear_all` as the window goes, removes it.
    unsafe { SetPropW(hwnd, name, Some(mark)) }.map_err(|e| refused(&e))
}

/// Removes property `name` from `hwnd`, a window of this copy or of the running one, if it is there.
#[allow(unsafe_code, reason = "Removes a property from a window of ours.")]
pub(crate) fn clear(hwnd: HWND, name: PCWSTR) {
    // SAFETY: removes only the number kept there; a missing one or a gone window gives an error, which is fine.
    let _ = unsafe { RemovePropW(hwnd, name) };
}

/// Removes each property of our window `hwnd` whose name begins with `head`, whichever copy put it there.
#[allow(unsafe_code, reason = "Lists our own window's properties.")]
pub(crate) fn clear_all(hwnd: HWND, head: &str) {
    unsafe extern "system" fn collect(_: HWND, name: PCWSTR, _: HANDLE, list: usize) -> BOOL {
        // A name Windows knows only by number has no text at that address, and none of ours is one.
        if name.0.addr() > usize::from(u16::MAX) {
            let names = std::ptr::with_exposed_provenance_mut::<Vec<Vec<u16>>>(list);
            // SAFETY: `list` is the address of the Vec passed below, alive and not borrowed during the call, and
            // Windows ends the name with a null.
            unsafe { (*names).push(name.as_wide().to_vec()) };
        }
        BOOL::from(true)
    }
    let mut names: Vec<Vec<u16>> = Vec::new();
    let list = std::ptr::from_mut(&mut names).expose_provenance();
    // SAFETY: the callback touches only `names`, which outlives the call; a window with none gives an error.
    let _ = unsafe { EnumPropsExW(hwnd, Some(collect), LPARAM(list.cast_signed())) };
    let head: Vec<u16> = head.encode_utf16().collect();
    for mut name in names.into_iter().filter(|n| n.starts_with(&head)) {
        name.push(0);
        clear(hwnd, PCWSTR(name.as_ptr()));
    }
}
