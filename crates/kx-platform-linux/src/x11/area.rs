//! The screens' maths over what X11 reports: each monitor's work area and the desktop's DPI, read as Qt's xcb plugin
//! reads them so the port and Qt's scale agree. Pure, so tested everywhere.

use kx_module_api::ports::{BASE_DPI, Rect, Screen};

/// The values of one desktop's `_NET_WORKAREA` entry: x, y, width, height.
const PER_DESKTOP: usize = 4;

/// The DPI the X resources `text` give on the line that starts with `key`, the last such line winning, as Qt's
/// `readXResources` reads `Xft.dpi`: a whole number, or a fraction rounded (Qt's fix for an old GNOME bug).
#[must_use]
pub(crate) fn xft_dpi(text: &str, key: &str) -> Option<u32> {
    let read = |value: &str| {
        let value = value.trim();
        let real = || value.parse::<f64>().ok().and_then(whole);
        value.parse::<u32>().ok().or_else(real)
    };
    let found = text
        .split('\n')
        .rev()
        .filter_map(|line| line.strip_prefix(key));
    found.filter_map(read).find(|&dpi| dpi > 0)
}

/// `real` rounded to the nearest whole number; `None` outside `u32`, or for not-a-number.
fn whole(real: f64) -> Option<u32> {
    let r = real.round();
    if !(0.0..=f64::from(u32::MAX)).contains(&r) {
        return None;
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked above to lie within u32"
    )]
    Some(r as u32)
}

/// The part `one` and `two` share; `None` when they share no pixel.
#[must_use]
pub(crate) fn intersect(one: Rect, two: Rect) -> Option<Rect> {
    let end = |at: i32, len: i32| i64::from(at) + i64::from(len);
    let (left, top) = (one.x.max(two.x), one.y.max(two.y));
    let right = end(one.x, one.w).min(end(two.x, two.w));
    let bottom = end(one.y, one.h).min(end(two.y, two.h));
    let span = |from: i32, to: i64| i32::try_from(to - i64::from(from)).ok().filter(|&n| n > 0);
    Some(Rect {
        x: left,
        y: top,
        w: span(left, right)?,
        h: span(top, bottom)?,
    })
}

/// The work area `values` (`_NET_WORKAREA`) give desktop `desktop`, else the first desktop's.
#[must_use]
pub(crate) fn desktop_area(values: &[u32], desktop: Option<u32>) -> Option<Rect> {
    let (entries, _) = values.as_chunks::<PER_DESKTOP>();
    let picked = desktop
        .and_then(|d| usize::try_from(d).ok())
        .and_then(|d| entries.get(d));
    rect_of(*picked.or_else(|| entries.first())?)
}

/// `monitor` cut by Mutter's per-monitor work areas `listed` (`_GTK_WORKAREAS_D<n>`) as GTK cuts it: each listed area
/// that meets it narrows it in turn. `None` when the list is empty or broken.
#[must_use]
pub(crate) fn monitor_area(monitor: Rect, listed: &[u32]) -> Option<Rect> {
    let (entries, rest) = listed.as_chunks::<PER_DESKTOP>();
    if entries.is_empty() || !rest.is_empty() {
        return None;
    }
    let areas: Option<Vec<Rect>> = entries.iter().map(|e| rect_of(*e)).collect();
    let narrowed = areas?
        .into_iter()
        .fold(monitor, |at, a| intersect(at, a).unwrap_or(at));
    Some(narrowed)
}

/// A work area's x, y, width and height as a rect; `None` past `i32`.
fn rect_of(entry: [u32; PER_DESKTOP]) -> Option<Rect> {
    let [left, top, wide, high] = entry.map(|n| i32::try_from(n).ok());
    Some(Rect {
        x: left?,
        y: top?,
        w: wide?,
        h: high?,
    })
}

/// Each monitor of `monitors` (its box and `RandR`'s primary flag) as a screen: its box cut by the per-monitor work
/// areas `listed`, else by the desktop's work area `area`, else whole, as with no window manager or an area that misses
/// it. Every screen takes `dpi`, as X11 has one DPI for all; exactly one is primary, the first flagged or the first.
#[must_use]
pub(crate) fn screens(
    monitors: &[(Rect, bool)],
    listed: &[u32],
    area: Option<Rect>,
    dpi: Option<u32>,
) -> Vec<Screen> {
    let primary = monitors.iter().position(|m| m.1).unwrap_or(0);
    let dpi = dpi.unwrap_or(BASE_DPI);
    let whole = |r: Rect| area.and_then(|a| intersect(r, a)).unwrap_or(r);
    let cut = |r: Rect| monitor_area(r, listed).unwrap_or_else(|| whole(r));
    monitors
        .iter()
        .enumerate()
        .map(|(i, &(rect, _))| Screen {
            rect: cut(rect),
            dpi,
            primary: i == primary,
        })
        .collect()
}

/// `r` in X11's 16-bit rectangle fields (x, y, width, height), each held at its range's end, and a negative size as
/// none.
#[must_use]
pub(crate) fn short(r: Rect) -> (i16, i16, u16, u16) {
    let pos = |v: i32| i16::try_from(v).unwrap_or(if v < 0 { i16::MIN } else { i16::MAX });
    let size = |v: i32| u16::try_from(v.max(0)).unwrap_or(u16::MAX);
    (pos(r.x), pos(r.y), size(r.w), size(r.h))
}

#[cfg(test)]
mod tests;
