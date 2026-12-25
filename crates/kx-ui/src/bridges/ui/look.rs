//! `Ui`'s look: the look to draw, light or dark as the user flips it, the debug churn's theme step, and the backdrop
//! behind a window.

use super::qobject;
use crate::bridges::harden::drawn_by_software;
use crate::bridges::qs;
use crate::hub::{Hub, NULL};
use cxx_qt_lib::QString;

impl qobject::Ui {
    pub(super) fn look_json(&self) -> QString {
        qs(&self.with(NULL.to_owned(), Hub::look_json))
    }

    #[cfg(debug_assertions)]
    pub(super) fn step_theme(&self) -> bool {
        self.with(false, Hub::step_theme)
    }

    pub(super) fn flip_mode(&self) -> bool {
        self.with(false, Hub::flip_mode)
    }

    /// No material shows behind a window drawn without the graphics card, so its plate stays solid.
    pub(super) fn backdrop(&self, title: &QString) -> bool {
        let title = title.to_string();
        !drawn_by_software() && self.with(false, |h| h.backdrop(&title))
    }
}
