//! What a freeze reads on Linux: the screens, the windows and the pointer from X11, and the pixels from the X server or,
//! on Wayland, the portal. Wayland tells no app of another's windows, so there the Window way finds none.

use super::portal::Shots;
use super::{TABLE, root};
use crate::x11::{Link, pointer, whole};
use kx_module_api::ports::{FreezeError, FrozenScreen, Pictures, Point, Rect};
use kx_platform::absent::NOT_BUILT;
use kx_platform::snip::{Desk, Seen};
use std::sync::Arc;
use std::thread;

/// The Linux desk, which joins the X server and the portal at its first freeze.
pub struct LinuxDesk {
    link: Link,
    /// The portal's screenshots, on Wayland.
    shots: Option<Shots>,
}

impl LinuxDesk {
    /// The desk of an X11 session.
    #[must_use]
    pub fn x11() -> Self {
        Self {
            link: Link::default(),
            shots: None,
        }
    }

    /// The desk of a Wayland session, whose screenshots `pictures` reads.
    #[must_use]
    pub fn wayland(pictures: Arc<dyn Pictures>) -> Self {
        Self {
            link: Link::default(),
            shots: Some(Shots::new(pictures)),
        }
    }
}

impl Desk for LinuxDesk {
    fn screens(&self) -> Vec<(Rect, u32)> {
        self.link.get().map(|x| whole(&x)).unwrap_or_default()
    }

    fn grab(&self, screens: &[(Rect, u32)]) -> Result<Vec<FrozenScreen>, FreezeError> {
        let t = TABLE.as_ref().ok_or(FreezeError::Refused(NOT_BUILT))?;
        thread::sleep(t.settle());
        if let Some(shots) = &self.shots {
            return shots.grab(t, screens);
        }
        let x = self.link.get().map_err(root::code)?;
        root::grab(&x, screens, t.codes.pixels)
    }

    fn windows(&self) -> Vec<(Rect, Seen)> {
        let told = || Some(root::windows(&*self.link.get().ok()?));
        let seen = self.shots.is_none().then(told).flatten();
        seen.unwrap_or_default()
    }

    fn pointer(&self) -> Point {
        let at = self.link.get().and_then(|x| pointer(&x));
        at.map_or(Point { x: 0, y: 0 }, |p| p.at)
    }
}
