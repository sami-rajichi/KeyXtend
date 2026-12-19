//! Caps Lock by the keyboards' lights (P15, ADR-0075): every compositor sets them, while GNOME before 49 and KDE never
//! say Caps Lock over EIS. The kernel lets any user read a light, which says nothing of what is typed.

use super::{Lights, TABLE};
use std::ffi::OsStr;
use std::fs;

impl Lights {
    /// True while a keyboard's Caps Lock light is on; `None` where no keyboard has one.
    pub(super) fn caps(&self) -> Option<bool> {
        let ours = |name: &OsStr| name.to_string_lossy().ends_with(&self.caps);
        let lights = fs::read_dir(&self.root).ok()?.flatten();
        lights
            .filter(|l| ours(&l.file_name()))
            .filter_map(|l| fs::read_to_string(l.path().join(&self.file)).ok())
            .map(|level| level.trim() != self.off)
            .reduce(|one, other| one || other)
    }
}

/// Caps Lock by this PC's lights; `None` where no keyboard has one.
pub(super) fn caps() -> Option<bool> {
    TABLE.as_ref()?.lights.caps()
}
