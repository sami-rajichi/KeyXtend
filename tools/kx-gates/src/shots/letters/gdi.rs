//! Sets the desk's words with Windows' own text drawing on a picture in memory, in the font files the book uses. The
//! fonts are added for this program alone and go with it.

use std::path::Path;

use windows::Win32::Foundation::{COLORREF, SIZE};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, AddFontResourceExW, BI_RGB, BITMAPINFO, BITMAPINFOHEADER,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, ETO_OPTIONS, ETO_RTLREADING, ExtTextOutW, FONT_CLIP_PRECISION, FR_PRIVATE,
    FW_NORMAL, GetTextExtentPoint32W, GetTextFaceW, HBITMAP, HDC, HFONT, HGDIOBJ,
    OUT_TT_ONLY_PRECIS, SelectObject, SetBkMode, SetTextAlign, SetTextColor, TA_LEFT,
    TA_RTLREADING, TRANSPARENT,
};
use windows::core::HSTRING;

use super::{Letters, Mask};
use crate::shots::area::{coord, len};
use crate::shots::paint::PIXEL;
use crate::win::size32;

/// White, as Windows writes a colour.
const WHITE: COLORREF = COLORREF(0x00FF_FFFF);
/// The longest family name read back.
const FACE_MAX: usize = 64;

/// A picture in memory that Windows can draw on, all zero at first.
pub struct Page {
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    bits: *const u8,
    bytes: usize,
}

impl Page {
    /// A page of `w` by `h` pixels.
    #[allow(
        unsafe_code,
        reason = "Makes a picture in memory, kept and let go by `Page`."
    )]
    pub fn new(w: i32, h: i32) -> Result<Self, String> {
        let (w, h) = (w.max(1), h.max(1));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size32::<BITMAPINFOHEADER>(),
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: the header is whole and outlives the call; each handle is let go in `drop`.
        unsafe {
            let dc = CreateCompatibleDC(None);
            let made = CreateDIBSection(
                None,
                &raw const info,
                DIB_RGB_COLORS,
                &raw mut bits,
                None,
                0,
            );
            let bitmap = made.map_err(|e| {
                let _ = DeleteDC(dc);
                format!("no picture in memory: {e}")
            })?;
            let before = SelectObject(dc, bitmap.into());
            Ok(Self {
                dc,
                bitmap,
                before,
                bits: bits.cast(),
                bytes: len(w) * len(h) * PIXEL,
            })
        }
    }

    /// What Windows draws on.
    pub fn dc(&self) -> HDC {
        self.dc
    }

    /// Its pixels as they are now.
    #[allow(unsafe_code, reason = "Reads the page's own pixels.")]
    pub fn pixels(&self) -> Vec<u8> {
        // SAFETY: the bitmap holds `bytes` bytes at `bits` as long as the page lives; the flush ends all drawing on it.
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::GdiFlush();
            std::slice::from_raw_parts(self.bits, self.bytes).to_vec()
        }
    }
}

impl Drop for Page {
    #[allow(unsafe_code, reason = "Lets go of the page's own handles.")]
    fn drop(&mut self) {
        // SAFETY: the handles are ours; the bitmap leaves the device before it goes.
        unsafe {
            SelectObject(self.dc, self.before);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// A font of the book at one size, for one direction.
pub struct Book {
    font: HFONT,
    rtl: bool,
}

impl Book {
    /// The font `family` in `file`, `px` pixels high, set right to left when `rtl`; refused when Windows would set
    /// another font in its place.
    pub fn new(file: &Path, family: &str, px: i32, rtl: bool) -> Result<Self, String> {
        Self::weighted(file, family, (px, FW_NORMAL.0), rtl)
    }

    /// `new` with letters as strong as `weight`, 400 being the usual one.
    pub fn weighted(
        file: &Path,
        family: &str,
        size: (i32, u32),
        rtl: bool,
    ) -> Result<Self, String> {
        Self::add(file, family)?;
        Self::named(family, size, rtl)
    }

    /// Has this program alone know the fonts in `file`, those of `family`, until it ends.
    #[allow(unsafe_code, reason = "Adds a font for this program alone.")]
    pub fn add(file: &Path, family: &str) -> Result<(), String> {
        let name = HSTRING::from(file);
        // SAFETY: the text outlives the call.
        if unsafe { AddFontResourceExW(&name, FR_PRIVATE, None) } == 0 {
            return Err(format!("the font {family} did not load from its file"));
        }
        Ok(())
    }

    /// The font `family` that Windows has or that was added, `px` pixels high and as strong as `weight`, set right to left
    /// when `rtl`; refused when Windows would set another font in its place.
    #[allow(unsafe_code, reason = "Makes a font ready, let go by `Book`.")]
    pub fn named(family: &str, (px, weight): (i32, u32), rtl: bool) -> Result<Self, String> {
        let face = HSTRING::from(family);
        let (weight, exact) = (i32::try_from(weight).unwrap_or(0), OUT_TT_ONLY_PRECIS);
        // SAFETY: the text outlives the call; the font is let go in `drop`.
        let font = unsafe {
            CreateFontW(
                -px,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                exact,
                FONT_CLIP_PRECISION::default(),
                ANTIALIASED_QUALITY,
                0,
                &face,
            )
        };
        let book = Self { font, rtl };
        let got = book.on(&Page::new(1, 1)?, face_of);
        if got == family {
            Ok(book)
        } else {
            Err(format!(
                "Windows sets {got:?} in place of the font {family}"
            ))
        }
    }

    /// Runs `f` with this font on `page`.
    #[allow(
        unsafe_code,
        reason = "Puts our font on our page and takes it off again."
    )]
    fn on<T>(&self, page: &Page, f: impl FnOnce(HDC) -> T) -> T {
        // SAFETY: the font and the page are ours and alive; the page's own font goes back before it is let go.
        unsafe {
            let before = SelectObject(page.dc(), self.font.into());
            let got = f(page.dc());
            SelectObject(page.dc(), before);
            got
        }
    }
}

/// The family of the font that `dc` draws with.
#[allow(unsafe_code, reason = "Reads a name into a local buffer.")]
fn face_of(dc: HDC) -> String {
    let mut name = [0u16; FACE_MAX];
    // SAFETY: the buffer is valid for its whole length.
    let n = unsafe { GetTextFaceW(dc, Some(&mut name)) };
    let text = name.get(..len(n)).unwrap_or_default();
    String::from_utf16_lossy(text)
        .trim_end_matches('\0')
        .to_string()
}

impl Drop for Book {
    #[allow(unsafe_code, reason = "Lets go of our own font.")]
    fn drop(&mut self) {
        // SAFETY: the font is ours and on no page any more.
        let _ = unsafe { DeleteObject(self.font.into()) };
    }
}

/// The width and height of `text` on `dc`.
#[allow(unsafe_code, reason = "A plain measurement into a local.")]
fn measured(dc: HDC, text: &[u16]) -> Result<(i32, i32), String> {
    let mut size = SIZE::default();
    // SAFETY: the text and the local outlive the call.
    let got = unsafe { GetTextExtentPoint32W(dc, text, &raw mut size) };
    if got.as_bool() {
        Ok((size.cx, size.cy))
    } else {
        Err("a word did not measure".into())
    }
}

impl Letters for Book {
    fn size(&self, text: &str) -> Result<(i32, i32), String> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        self.on(&Page::new(1, 1)?, |dc| measured(dc, &wide))
    }

    fn edges(&self, text: &str) -> Result<Vec<i32>, String> {
        let page = Page::new(1, 1)?;
        let ends = text.char_indices().map(|(at, _)| at).chain([text.len()]);
        self.on(&page, |dc| {
            let to = |end: usize| {
                let part: Vec<u16> = text[..end].encode_utf16().collect();
                if part.is_empty() {
                    Ok(0)
                } else {
                    measured(dc, &part).map(|s| s.0)
                }
            };
            ends.map(to).collect()
        })
    }

    #[allow(unsafe_code, reason = "Writes one word on our own page.")]
    fn mask(&self, text: &str) -> Result<Mask, String> {
        let ((w, h), wide) = (self.size(text)?, HSTRING::from(text));
        let page = Page::new(w, h)?;
        let (align, options) = if self.rtl {
            (TA_LEFT | TA_RTLREADING, ETO_RTLREADING)
        } else {
            (TA_LEFT, ETO_OPTIONS::default())
        };
        let count = u32::try_from(wide.len()).unwrap_or(0);
        let done = self.on(&page, |dc| {
            // SAFETY: the page is ours and the text outlives the call.
            unsafe {
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, WHITE);
                SetTextAlign(dc, align);
                ExtTextOutW(dc, 0, 0, options, None, &wide, count, None).as_bool()
            }
        });
        if !done {
            return Err("a word did not draw".into());
        }
        let ink: Vec<u8> = page
            .pixels()
            .as_chunks::<PIXEL>()
            .0
            .iter()
            .map(|p| p[1])
            .collect();
        debug_assert_eq!(coord(ink.len()), w.max(1) * h.max(1));
        Ok(Mask { w, h, ink })
    }
}

#[cfg(test)]
mod tests;
