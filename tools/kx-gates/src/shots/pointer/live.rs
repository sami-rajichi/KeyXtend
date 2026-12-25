//! The system's own pointer: where it is and which it is, and its arrow and thin text pointer drawn in memory at any size,
//! from the files the owner's Windows uses. Nothing here moves it or draws on the screen.

use std::path::PathBuf;

use kx_module_api::ports::Point;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Gdi::{BLACKNESS, DeleteObject, HGDIOBJ, PatBlt, WHITENESS};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, CopyImage, DI_NORMAL, DestroyCursor, DrawIconEx, GetCursorInfo,
    GetIconInfo, HCURSOR, ICONINFO, IDC_ARROW, IDC_IBEAM, IMAGE_CURSOR, LR_COPYFROMRESOURCE,
    LR_LOADFROMFILE, LoadCursorW, LoadImageW,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::{Shape, Sprite, Sprites};
use crate::shots::letters::gdi::Page;
use crate::win::size32;

/// The owner's pointers in the registry.
const POINTERS: PCWSTR = w!("Control Panel\\Cursors");
/// The longest path read.
const PATH_MAX: usize = 1024;

/// The pointer now: where its tip is, and the handle of its shape; none while it is hidden.
#[allow(unsafe_code, reason = "A plain query into a local with its size set.")]
pub fn now() -> Option<(Point, isize)> {
    let mut info = CURSORINFO {
        cbSize: size32::<CURSORINFO>(),
        ..Default::default()
    };
    // SAFETY: a plain query into a local whose size is set.
    unsafe { GetCursorInfo(&raw mut info) }.ok()?;
    let at = Point {
        x: info.ptScreenPos.x,
        y: info.ptScreenPos.y,
    };
    (info.flags == CURSOR_SHOWING).then_some((at, info.hCursor.0 as isize))
}

/// One of the system's pointers: its name in the registry, and Windows' own number for it.
#[derive(Clone, Copy)]
struct Kind {
    name: PCWSTR,
    id: PCWSTR,
}

const ARROW: Kind = Kind {
    name: w!("Arrow"),
    id: IDC_ARROW,
};
const BEAM: Kind = Kind {
    name: w!("IBeam"),
    id: IDC_IBEAM,
};

/// Which pointer shows now; none while it is hidden.
#[allow(unsafe_code, reason = "Asks for shared system pointers.")]
pub fn shape() -> Option<Shape> {
    let (_, now) = now()?;
    // SAFETY: a shared system pointer needs no release.
    let is = |kind: Kind| unsafe { LoadCursorW(None, kind.id) }.is_ok_and(|c| c.0 as isize == now);
    Some(if is(ARROW) {
        Shape::Arrow
    } else if is(BEAM) {
        Shape::Beam
    } else {
        Shape::Other
    })
}

/// The file of the owner's pointer `name`; none when Windows' built-in one is used.
#[allow(unsafe_code, reason = "Reads one registry text into a local buffer.")]
fn file(name: PCWSTR) -> Option<PathBuf> {
    let mut text = [0u16; PATH_MAX];
    let mut size = u32::try_from(size_of_val(&text)).ok()?;
    // SAFETY: the buffer and its size in bytes match; the call ends the text with a zero.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            POINTERS,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&raw mut size),
        )
    };
    let end = text.iter().position(|c| *c == 0)?;
    (read.is_ok() && end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&text[..end])))
}

/// A pointer loaded for us alone, let go when dropped.
struct Loaded(HCURSOR);

impl Drop for Loaded {
    #[allow(unsafe_code, reason = "Lets go of our own pointer.")]
    fn drop(&mut self) {
        // SAFETY: the handle is ours and used no more.
        let _ = unsafe { DestroyCursor(self.0) };
    }
}

/// The owner's pointer of `kind`, `px` pixels large, or Windows' own when it has no file.
#[allow(
    unsafe_code,
    reason = "Loads a pointer's picture; the handle is kept in `Loaded`."
)]
fn load(kind: Kind, px: i32) -> Result<Loaded, String> {
    let from_file = file(kind.name).and_then(|f| {
        let name = HSTRING::from(f.as_path());
        // SAFETY: the name outlives the call; the handle is ours alone.
        unsafe { LoadImageW(None, &name, IMAGE_CURSOR, px, px, LR_LOADFROMFILE) }.ok()
    });
    let built_in = || {
        // SAFETY: a shared system pointer needs no release; the copy, made from its file as large as asked, is ours.
        unsafe {
            LoadCursorW(None, kind.id).and_then(|c| {
                let own = HANDLE(c.0);
                CopyImage(own, IMAGE_CURSOR, px, px, LR_COPYFROMRESOURCE)
            })
        }
        .map_err(|e| format!("the system's pointer did not load: {e}"))
    };
    let handle: HANDLE = from_file.map_or_else(built_in, Ok)?;
    Ok(Loaded(HCURSOR(handle.0)))
}

/// Where the tip of `pointer` is, from its corner.
#[allow(
    unsafe_code,
    reason = "Asks for a pointer's parts and lets go of the copies made."
)]
fn tip(pointer: &Loaded) -> Result<Point, String> {
    let mut info = ICONINFO::default();
    // SAFETY: the pointer is alive; the two pictures the call makes are let go below.
    unsafe {
        GetIconInfo(pointer.0.into(), &raw mut info)
            .map_err(|e| format!("the pointer's tip did not read: {e}"))?;
        for made in [info.hbmMask, info.hbmColor] {
            let _ = DeleteObject(HGDIOBJ(made.0));
        }
    }
    let side = |v: u32| i32::try_from(v).unwrap_or(0);
    Ok(Point {
        x: side(info.xHotspot),
        y: side(info.yHotspot),
    })
}

/// The system's arrow and thin text pointer as sprites `px` pixels large.
pub fn sprites(px: i32) -> Result<Sprites, String> {
    Ok(Sprites {
        arrow: sprite(ARROW, px)?,
        beam: sprite(BEAM, px)?,
    })
}

/// The system's pointer of `kind` as a sprite `px` pixels large.
#[allow(
    unsafe_code,
    reason = "Draws our own pointer on our own picture in memory."
)]
fn sprite(kind: Kind, px: i32) -> Result<Sprite, String> {
    let pointer = load(kind, px)?;
    let drawn = |ground| {
        let page = Page::new(px, px)?;
        // SAFETY: the page is our own picture in memory and the pointer is alive.
        unsafe {
            let _ = PatBlt(page.dc(), 0, 0, px, px, ground);
            DrawIconEx(
                page.dc(),
                0,
                0,
                pointer.0.into(),
                px,
                px,
                0,
                None,
                DI_NORMAL,
            )
            .map_err(|e| format!("the pointer did not draw: {e}"))?;
        }
        Ok::<_, String>(page.pixels())
    };
    let sprite = Sprite::between(
        &drawn(BLACKNESS)?,
        &drawn(WHITENESS)?,
        (px, px),
        tip(&pointer)?,
    );
    if sprite.shows() {
        Ok(sprite)
    } else {
        Err("the system's pointer came out empty".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::paint::Canvas;

    #[test]
    fn the_systems_arrow_is_drawn_at_twice_its_size_with_its_tip_at_the_upper_left() {
        let arrow = sprites(64).expect("pointers").arrow;
        let at = Point { x: 100, y: 100 };
        let all = arrow.cover(at);
        assert!(
            (95..=100).contains(&all.x) && (95..=100).contains(&all.y),
            "{all:?}"
        );
        assert!(
            (16..=64).contains(&all.w) && (24..=64).contains(&all.h),
            "{all:?}"
        );
    }

    #[test]
    fn the_thin_pointer_is_high_and_clearly_seen_on_both_papers() {
        let beam = sprites(96).expect("pointers").beam;
        let at = Point { x: 48, y: 48 };
        let all = beam.cover(at);
        assert!(all.h > 2 * all.w && all.h > 32, "{all:?}");
        let table = crate::shots::table::tests::shipped();
        for look in &table.look {
            let paper = Canvas::new(96, 96, look.ground);
            let got = f64::from(beam.contrast(&paper, at));
            assert!(got >= table.contrast, "{}: {got}", look.name);
        }
    }
}
