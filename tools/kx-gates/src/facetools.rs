//! Clicks only where the window is on top: G25's keys.
#![cfg(windows)]

use windows::Win32::Foundation::{HWND, POINT};

use crate::{mouse, win};

/// Clicks `p` only when `owner` is the window on top there, so no other window is ever clicked.
pub fn click_on(owner: HWND, p: POINT) -> Result<(), String> {
    let top = win::root_at(p);
    if top != owner {
        return Err(format!("{} covers {},{}", win::describe(top), p.x, p.y));
    }
    mouse::click_at(p)
}
