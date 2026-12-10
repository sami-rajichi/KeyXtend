//! The shortcuts layer in the face's state (spec §4.2): its pages from the settings and the shortcuts the platform
//! knows, showing and hiding it, its pages, and the board it draws.

use super::Inner;
use crate::face::REDRAW;
use crate::layer::Layer;
use crate::run::Ports;
use crate::settings::KeyboardSettings;
use crate::spec::BoardSpec;
use crate::view::{BoardView, SHORTCUT_ICON_PREFIX, SHORTCUT_NAME_PREFIX, board_view, with_layer};
use kx_module_api::HostOs;
use kx_module_api::ports::{FaceReply, FaceShortcut, ShortcutId, ShortcutInfo};
use std::collections::HashSet;

/// A hidden layer over the pages of `settings` that the shortcuts of `ports` know, and what they know.
pub(super) fn hidden(
    spec: &BoardSpec,
    ports: &Ports,
    settings: &KeyboardSettings,
) -> (Layer, Vec<ShortcutInfo>) {
    let known = ports.shortcuts.known();
    let layer = Layer::new(spec.layer_grid(), &settings.shortcut_pages, &ids(&known));
    (layer, known)
}

impl Inner {
    /// Takes the pages of `settings` and what the shortcuts of `ports` know; a shown layer stays, on a page in range,
    /// unless the side block goes, taking the Shortcuts key with it.
    pub(super) fn relayer(&mut self, ports: &Ports, settings: &KeyboardSettings) {
        self.known = ports.shortcuts.known();
        self.layer
            .renew(&settings.shortcut_pages, &ids(&self.known));
        if !settings.side && self.layer.shown() {
            self.layer.toggle();
        }
    }

    /// True while the side block shows.
    pub(in crate::face) fn side(&self) -> bool {
        self.settings.side
    }

    /// The shortcuts the platform knows, in its order, by the layer's name and icon keys.
    pub(in crate::face) fn shortcuts(&self) -> Vec<FaceShortcut> {
        let named = |k: &ShortcutInfo| FaceShortcut {
            id: k.id.clone(),
            name: format!("{SHORTCUT_NAME_PREFIX}{}", k.id.as_str()),
            icon: format!("{SHORTCUT_ICON_PREFIX}{}", k.id.as_str()),
        };
        self.known.iter().map(named).collect()
    }

    /// Shows or hides the layer; false, changing nothing, when it has nothing to show. Showing it hides the pad, so a
    /// pointer resting there is off it.
    pub(in crate::face) fn flip(&mut self) -> bool {
        let any = self.layer.any();
        if any {
            self.layer.toggle();
            self.hovered(false);
        }
        any
    }

    /// True while the layer shows.
    pub(in crate::face) fn layered(&self) -> bool {
        self.layer.shown()
    }

    /// Turns the layer to its next page, the first after the last, redrawing both when it turned.
    pub(in crate::face) fn next_page(&mut self) -> FaceReply {
        let before = self.layer.page();
        self.layer.next_page();
        if self.layer.page() == before {
            FaceReply::default()
        } else {
            REDRAW
        }
    }

    /// True when the layer draws key `id` now.
    pub(in crate::face) fn drawn(&self, id: &str) -> bool {
        self.layer.cells().iter().any(|c| c.key.id() == id)
    }

    /// The board at its size now on `host`, with the layer's keys while it shows.
    pub(in crate::face) fn board(&self, spec: &BoardSpec, host: HostOs) -> BoardView {
        let mut view = board_view(spec, &self.settings, self.sizer.size(), host);
        with_layer(&mut view, spec, &self.layer, &self.known);
        view
    }
}

/// The ids in `known`.
fn ids(known: &[ShortcutInfo]) -> HashSet<ShortcutId> {
    known.iter().map(|k| k.id.clone()).collect()
}
