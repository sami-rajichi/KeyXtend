//! Copies the box from the screen: with Windows' desktop duplication, which hands over every picture the screen shows
//! with its own time, or, where that fails, with plain screen copies paced by the compositor.

use kx_module_api::ports::{Point, Rect};
use kx_platform_windows::ticks_to_us;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::Performance::QueryPerformanceFrequency;

use super::film::Copy;
use super::film::roll::{Eye, Seen};
use super::pointer::live;
use crate::shot;

mod duplicate;

use duplicate::Duplicate;

/// The eye for the box `area`: desktop duplication when it opens, else plain copies with the reason in their name.
pub fn open(area: Rect) -> Box<dyn Eye> {
    match Duplicate::open(area) {
        Ok(eye) => Box::new(eye),
        Err(why) => Box::new(Plain { area, why }),
    }
}

/// Where the pointer's tip is; none while it is hidden.
fn pointer() -> Option<Point> {
    live::now().map(|(at, _)| at)
}

/// `ticks` of Windows' counter in µs, on the clock of `now_us`.
#[allow(unsafe_code, reason = "A plain query into a local.")]
fn us(ticks: i64) -> i64 {
    let mut freq = 0;
    // SAFETY: a plain query into a local.
    let _ = unsafe { QueryPerformanceFrequency(&raw mut freq) };
    i64::try_from(ticks_to_us(ticks, freq)).unwrap_or(i64::MAX)
}

/// Plain copies, one after each picture the compositor finished.
struct Plain {
    area: Rect,
    why: String,
}

impl Eye for Plain {
    #[allow(unsafe_code, reason = "Waits for the compositor.")]
    fn next(&mut self, _: u64) -> Result<Seen, String> {
        // SAFETY: a plain wait that touches nothing of ours; a failure only means the next copy comes sooner.
        let _ = unsafe { DwmFlush() };
        let at_us = spike_core::clock::now_us();
        let r = windows::Win32::Foundation::RECT {
            left: self.area.x,
            top: self.area.y,
            right: self.area.x + self.area.w,
            bottom: self.area.y + self.area.h,
        };
        Ok(Seen::New(Copy {
            at_us,
            bgra: shot::of_box(&r)?.bgra,
            lost: None,
            pointer: pointer(),
        }))
    }

    fn way(&self) -> String {
        format!(
            "plain screen copies, as desktop duplication did not open: {}",
            self.why
        )
    }
}
