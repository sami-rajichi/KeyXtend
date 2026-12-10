//! The theme cards' pictures (P13): each shipped theme's light and dark look, cut from kx-theme's look view to what a
//! keyboard in miniature draws. They keep each theme's own colours in high contrast, as a theme's preview does.

use crate::hub::look::narrow;
use crate::hub::{Hub, json};
use kx_platform::ui::SysLook;
use kx_theme::{Cap, LookChoice, LookView, ModeChoice, Rgba, Skirt, look_view};
use serde::Serialize;
use std::collections::BTreeMap;

/// A theme in one mode as its picture draws it, under the look view's own names, so QML reads either the same way.
#[derive(Serialize)]
struct Picture {
    palette: Inks,
    look: Corners,
}

/// The plate and the key fills a picture paints, with a sculpted theme's skirts.
#[derive(Serialize)]
struct Inks {
    plate: Rgba,
    key: Rgba,
    key_mod: Rgba,
    enter: Rgba,
    danger: Rgba,
    skirt: Option<Skirt>,
}

/// How the theme builds its caps and rounds its keys and plate.
#[derive(Serialize)]
struct Corners {
    cap: Cap,
    key_radius_px: f32,
    window_radius_px: f32,
}

/// One theme's pictures.
#[derive(Serialize)]
struct Pair {
    light: Picture,
    dark: Picture,
}

impl Hub {
    /// Each shipped theme's pictures as JSON `{id: {light, dark}}`, with the accent where a theme takes it, checked on
    /// the face's row as the keyboard's is; call it on the Qt thread.
    #[must_use]
    pub fn settings_looks(&self) -> String {
        let (choice, sys, face) = {
            let live = self.lock();
            (live.settings.choice(), live.sys, live.face.clone())
        };
        let sys = SysLook {
            contrast: None,
            ..sys
        };
        let row = face.map(|f| narrow(f.row_px()));
        let drawn = |id: &str, mode| {
            let c = LookChoice {
                theme: id.to_owned(),
                mode,
                ..choice.clone()
            };
            look_view(&self.themes, &c, &sys, row).map(|v| picture(&v))
        };
        let pairs: BTreeMap<&str, Pair> = self
            .themes
            .list
            .iter()
            .filter_map(|t| {
                let id = t.look.id.as_str();
                let pair = Pair {
                    light: drawn(id, ModeChoice::Light)?,
                    dark: drawn(id, ModeChoice::Dark)?,
                };
                Some((id, pair))
            })
            .collect();
        json(&pairs)
    }
}

/// What a picture takes of look view `v`.
fn picture(v: &LookView<'_>) -> Picture {
    let p = &v.palette;
    Picture {
        palette: Inks {
            plate: p.plate,
            key: p.key,
            key_mod: p.key_mod,
            enter: p.enter,
            danger: p.danger,
            skirt: p.skirt,
        },
        look: Corners {
            cap: v.look.cap.clone(),
            key_radius_px: v.look.key_radius_px,
            window_radius_px: v.look.window_radius_px,
        },
    }
}
