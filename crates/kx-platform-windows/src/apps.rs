//! The open apps (P13): the visible apps but ours, one row per app id, front first, for the list of apps that need
//! real key presses. Which windows count, the rows and the icon's colours are pure and tested everywhere; `win` asks
//! Windows.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "Only the Windows list runs this logic; tests cover it everywhere."
    )
)]

use kx_module_api::Redacted;
use kx_module_api::ports::{BGRX_BYTES, Pixels, RGBA_BYTES};
use kx_platform::ui::OpenApp;

use crate::window::Traits;

#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use win::WinApps;

/// The largest icon side drawn, in physical pixels: the system's largest icon, so a bad size cannot fill memory.
pub const ICON_MOST_PX: u32 = 256;
/// The colour bytes of a drawn pixel (blue, green, red), before its unused fourth byte.
const COLOURS: u8 = 3;
/// A channel's full value.
const FULL: u16 = 255;

/// The window calls the list makes: Win32 on Windows, a fake in tests.
pub(crate) trait Desk {
    /// A top-level window.
    type Window: Copy;

    /// Every top-level window, front first.
    fn windows(&self) -> Vec<Self::Window>;

    /// What `window` shows of itself.
    fn traits(&self, window: Self::Window) -> Traits;

    /// The app id of `window`'s program; `None` when the system will not say.
    fn app(&self, window: Self::Window) -> Option<String>;

    /// The title of `window`.
    fn title(&self, window: Self::Window) -> String;

    /// The icon of `window`, at the side asked for; `None` when it has none.
    fn icon(&self, window: Self::Window) -> Option<Pixels>;
}

/// The open apps on `desk`: windows that stand for their app, one row per app id (case aside, the front one wins), at
/// most `most`. A title and an icon are read only for a row.
pub(crate) fn open<D: Desk>(desk: &D, most: usize) -> Vec<OpenApp> {
    let mut rows: Vec<OpenApp> = Vec::new();
    for window in desk.windows() {
        if rows.len() >= most {
            break;
        }
        if !desk.traits(window).listed() {
            continue;
        }
        let Some(id) = desk.app(window) else {
            continue;
        };
        if rows.iter().any(|r| same(&r.id, &id)) {
            continue;
        }
        let title = Redacted::new(desk.title(window));
        let icon = desk.icon(window);
        rows.push(OpenApp { id, title, icon });
    }
    rows
}

/// The side to draw an icon asked `px` square: at most `ICON_MOST_PX`; `None` for 0, which draws nothing.
pub(crate) fn icon_side(px: u32) -> Option<u32> {
    (px > 0).then(|| px.min(ICON_MOST_PX))
}

/// True when app ids `a` and `b` name the same program, case aside, as the keyboard compares `key_apps`.
fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// A `width` by `height` icon drawn once over black and once over white, as raw pixels top row first, as straight
/// RGBA; `None` when the two draws do not fill that size or every pixel is clear.
pub(crate) fn pixels(black: &[u8], white: &[u8], width: u32, height: u32) -> Option<Pixels> {
    let count = usize::try_from(width)
        .ok()?
        .checked_mul(usize::try_from(height).ok()?)?;
    let len = count.checked_mul(BGRX_BYTES)?;
    if black.len() != len || white.len() != len {
        return None;
    }
    let (on_black, on_white) = (black.as_chunks().0, white.as_chunks().0);
    let rgba: Vec<u8> = on_black.iter().zip(on_white).flat_map(unblend).collect();
    let (each, _) = rgba.as_chunks::<RGBA_BYTES>();
    if each.iter().all(|[.., alpha]| *alpha == 0) {
        return None;
    }
    Pixels::new(width, height, rgba, width.max(height))
}

/// One pixel as straight RGBA from its draw over black and over white: the white shows through by the clear share,
/// and the black draw is the colour times the alpha. A pixel drawn lighter on black (an inverted mask) reads opaque.
fn unblend((black, white): (&[u8; BGRX_BYTES], &[u8; BGRX_BYTES])) -> [u8; RGBA_BYTES] {
    let colours = usize::from(COLOURS);
    let through: u16 = (black[..colours].iter().zip(&white[..colours]))
        .map(|(b, w)| u16::from(w.saturating_sub(*b)))
        .sum();
    let n = u16::from(COLOURS);
    let alpha = FULL - (through + n / 2) / n;
    if alpha == 0 {
        return [0; RGBA_BYTES];
    }
    let straight = |c: u8| {
        let value = (u32::from(c) * u32::from(FULL) + u32::from(alpha / 2)) / u32::from(alpha);
        u8::try_from(value).unwrap_or(u8::MAX)
    };
    let [b, g, r, _] = *black;
    [
        straight(r),
        straight(g),
        straight(b),
        u8::try_from(alpha).unwrap_or(u8::MAX),
    ]
}

#[cfg(test)]
mod tests;
