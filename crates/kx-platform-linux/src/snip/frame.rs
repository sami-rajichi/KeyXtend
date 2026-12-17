//! A window's frame on the screen from what X11 tells of it: its own box, the shadow its app draws inside that box, or
//! the frame the window manager draws around it.

use kx_module_api::ports::Rect;

/// The box a user sees for a window whose own box is `client`: without the `shadow` its app draws in it
/// (`_GTK_FRAME_EXTENTS`), else with the `frame` around it (`_NET_FRAME_EXTENTS`), each left, right, top and bottom.
pub(super) fn framed(client: Rect, shadow: &[u32], frame: &[u32]) -> Rect {
    if let Some([left, right, top, bottom]) = sides(shadow) {
        grown(client, [-left, -right, -top, -bottom])
    } else {
        sides(frame).map_or(client, |by| grown(client, by))
    }
}

/// The four sides `listed` gives; `None` when there are not four, or one is past what a screen holds.
fn sides(listed: &[u32]) -> Option<[i32; 4]> {
    let four: [u32; 4] = listed.try_into().ok()?;
    let mut out = [0; 4];
    for (to, from) in out.iter_mut().zip(four) {
        *to = i16::try_from(from).ok()?.into();
    }
    Some(out)
}

/// `rect` with each side moved out by its part of `by`: left, right, top and bottom.
fn grown(rect: Rect, [left, right, top, bottom]: [i32; 4]) -> Rect {
    Rect {
        x: rect.x - left,
        y: rect.y - top,
        w: rect.w + left + right,
        h: rect.h + top + bottom,
    }
}
