//! Desktop duplication: the graphics card copies the box alone out of each picture the screen shows, so nothing beside
//! it ever reaches this program's memory.

use kx_module_api::ports::Rect;
use spike_core::clock::now_us;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_ROTATION_IDENTITY, DXGI_MODE_ROTATION_UNSPECIFIED,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter1,
    IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
};
use windows::core::Interface;

use super::{pointer, us};
use crate::shots::area::{self, len};
use crate::shots::film::Copy;
use crate::shots::film::roll::{Eye, Seen};
use crate::shots::paint::PIXEL;

/// The duplication of the screen that holds the box.
pub struct Duplicate {
    source: IDXGIOutputDuplication,
    context: ID3D11DeviceContext,
    /// The box in memory we can read.
    page: ID3D11Texture2D,
    /// The box on its screen.
    part: Rect,
    /// A picture is held and must go back before the next.
    held: bool,
    /// The last picture of the box, for when the pointer alone moved.
    last: Vec<u8>,
    /// The pointer is part of the pictures, so it must not be laid in again.
    baked: bool,
}

/// `e` in words, after what was tried.
fn fail(what: &str) -> impl Fn(windows::core::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

/// The screen that holds all of `area`, with its graphics card and its box.
#[allow(
    unsafe_code,
    reason = "Plain queries of the system's graphics objects."
)]
fn screen(area: Rect) -> Result<(IDXGIAdapter1, IDXGIOutput1, Rect), String> {
    // SAFETY: plain calls on live objects; the lists end with an error.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(fail("no graphics"))?;
        for card in (0..).map_while(|n| factory.EnumAdapters1(n).ok()) {
            for output in (0..).map_while(|n| card.EnumOutputs(n).ok()) {
                let desc = output
                    .GetDesc()
                    .map_err(fail("a screen did not tell its box"))?;
                let all = area::from_win(&desc.DesktopCoordinates);
                if !area::holds(all, area) {
                    continue;
                }
                let turned = desc.Rotation != DXGI_MODE_ROTATION_IDENTITY;
                if turned && desc.Rotation != DXGI_MODE_ROTATION_UNSPECIFIED {
                    return Err("the screen is turned".into());
                }
                let output = output.cast().map_err(fail("an old kind of screen"))?;
                return Ok((card, output, all));
            }
        }
    }
    Err("no graphics card shows the whole box".into())
}

/// A picture of `w` by `h` pixels that `device` fills and we read.
#[allow(unsafe_code, reason = "Makes a texture on our own device.")]
fn page(device: &ID3D11Device, w: i32, h: i32) -> Result<ID3D11Texture2D, String> {
    let side = |v: i32| u32::try_from(v).unwrap_or(0);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: side(w),
        Height: side(h),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_STAGING,
        CPUAccessFlags: u32::try_from(D3D11_CPU_ACCESS_READ.0).unwrap_or(0),
        ..Default::default()
    };
    let mut made = None;
    // SAFETY: the description and the local outlive the call.
    unsafe { device.CreateTexture2D(&raw const desc, None, Some(&raw mut made)) }
        .map_err(fail("no memory for the box"))?;
    made.ok_or_else(|| "no memory for the box".into())
}

impl Duplicate {
    /// Opens it for `area`, which must lie on one screen.
    #[allow(
        unsafe_code,
        reason = "Makes our own graphics device and the duplication."
    )]
    pub fn open(area: Rect) -> Result<Self, String> {
        let (card, output, all) = screen(area)?;
        let (mut device, mut context) = (None, None);
        // SAFETY: the card is live and the locals outlive the calls.
        let source = unsafe {
            D3D11CreateDevice(
                &card,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&raw mut device),
                None,
                Some(&raw mut context),
            )
            .map_err(fail("no graphics device"))?;
            let device: &ID3D11Device = device.as_ref().ok_or("no graphics device")?;
            output.DuplicateOutput(device).map_err(fail("refused"))?
        };
        // SAFETY: a plain query of the live duplication.
        let format = unsafe { source.GetDesc() }.ModeDesc.Format;
        if format != DXGI_FORMAT_B8G8R8A8_UNORM {
            return Err(format!(
                "the screen shows more colours than 8 bits hold ({})",
                format.0
            ));
        }
        let device = device.ok_or("no graphics device")?;
        Ok(Self {
            source,
            context: context.ok_or("no graphics device")?,
            page: page(&device, area.w, area.h)?,
            part: area::within(area, all),
            held: false,
            last: Vec::new(),
            baked: false,
        })
    }

    /// Copies the box out of `picture` into our memory.
    #[allow(
        unsafe_code,
        reason = "Copies on our own device and reads our own texture."
    )]
    fn copy(&self, picture: &IDXGIResource) -> Result<Vec<u8>, String> {
        let side = |v: i32| u32::try_from(v).unwrap_or(0);
        let r = self.part;
        let part = D3D11_BOX {
            left: side(r.x),
            top: side(r.y),
            front: 0,
            right: side(r.x + r.w),
            bottom: side(r.y + r.h),
            back: 1,
        };
        let mut at = D3D11_MAPPED_SUBRESOURCE::default();
        let (line, rows) = (len(r.w) * PIXEL, len(r.h));
        let mut bgra = Vec::with_capacity(line * rows);
        // SAFETY: both textures are of one format and the part lies in both; the mapped rows hold `line` bytes each,
        // `RowPitch` apart, until the unmapping.
        unsafe {
            let texture: ID3D11Texture2D = picture.cast().map_err(fail("no picture"))?;
            let (page, ctx) = (&self.page, &self.context);
            ctx.CopySubresourceRegion(page, 0, 0, 0, 0, &texture, 0, Some(&raw const part));
            ctx.Map(page, 0, D3D11_MAP_READ, 0, Some(&raw mut at))
                .map_err(fail("the copy did not read"))?;
            let first: *const u8 = at.pData.cast();
            for row in 0..rows {
                let from = first.add(row * usize::try_from(at.RowPitch).unwrap_or(0));
                bgra.extend_from_slice(std::slice::from_raw_parts(from, line));
            }
            ctx.Unmap(page, 0);
        }
        Ok(bgra)
    }

    /// Gives the held picture back.
    #[allow(unsafe_code, reason = "A plain call on the live duplication.")]
    fn give_back(&mut self) {
        if std::mem::replace(&mut self.held, false) {
            // SAFETY: a picture is held; a failure shows at the next one.
            let _ = unsafe { self.source.ReleaseFrame() };
        }
    }
}

impl Eye for Duplicate {
    #[allow(
        unsafe_code,
        reason = "Takes the next picture from the live duplication."
    )]
    fn next(&mut self, wait_ms: u64) -> Result<Seen, String> {
        self.give_back();
        let (mut info, mut picture) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
        let wait = u32::try_from(wait_ms).unwrap_or(u32::MAX);
        // SAFETY: the locals outlive the call; what it gives is let go by `give_back`.
        let got = unsafe {
            self.source
                .AcquireNextFrame(wait, &raw mut info, &raw mut picture)
        };
        match got {
            Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(Seen::Nothing(now_us())),
            Err(e) => return Err(format!("Windows stopped handing over the screen: {e}")),
            Ok(()) => self.held = true,
        }
        if self.last.is_empty() && info.LastPresentTime == 0 {
            // Some graphics cards hand an empty picture over before the first one the screen shows.
            return Ok(Seen::Nothing(now_us()));
        }
        let shown = pointer();
        if info.LastMouseUpdateTime != 0 {
            self.baked = shown.is_some() && !info.PointerPosition.Visible.as_bool();
        }
        let drew = info.LastPresentTime != 0;
        if let Some(picture) = picture.filter(|_| drew) {
            self.last = self.copy(&picture)?;
        }
        let ticks = info.LastPresentTime.max(info.LastMouseUpdateTime);
        let unseen = info.AccumulatedFrames.saturating_sub(1);
        Ok(Seen::New(Copy {
            at_us: if ticks == 0 { now_us() } else { us(ticks) },
            bgra: self.last.clone(),
            lost: Some(if drew { unseen } else { 0 }),
            pointer: shown.filter(|_| !self.baked),
        }))
    }

    fn way(&self) -> String {
        "desktop duplication".into()
    }
}

impl Drop for Duplicate {
    fn drop(&mut self) {
        self.give_back();
    }
}
