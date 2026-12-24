//! The Settings window's own place in the taskbar (P14): what its icon is drawn from and how large, and its button
//! there, which the system's adapter gives it while it is open.

use crate::geom::whole;
use crate::hub::Hub;
use kx_platform::ui::TrayImage;

/// How the window's icon is drawn on a screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconPlan {
    /// Settings' full and small drawings, as files of the bundled icons.
    pub drawings: [String; 2],
    /// A side below this takes the small one.
    pub small_below: i32,
    /// The sides to draw, in pixels, smallest first; the last is the large one.
    pub sides: Vec<i32>,
}

impl Hub {
    /// The icon's plan on a screen of `scale`: each side the tokens give at that scale, then their large one. A scale
    /// that is no size counts as 100 %.
    #[must_use]
    pub fn settings_icon(&self, scale: f64) -> IconPlan {
        let (app, shape) = (&self.themes.icons.app, &self.themes.shape.settings);
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let large = i32::from(shape.large_icon_px);
        let at = |px: &u16| whole(f64::from(*px) * scale).max(1);
        let sides = shape.icon_px.iter().map(at).filter(|side| *side < large);
        IconPlan {
            drawings: [app.gear.clone(), app.gear_small.clone()],
            small_below: i32::from(app.small_below),
            sides: sides.chain([large]).collect(),
        }
    }

    /// Gives the open window, under the title it carries, a taskbar button of its own with `icon` where the system asks
    /// for one; refused, it shows under the app's name and the log says why.
    pub fn settings_dress(&self, icon: &TrayImage) -> bool {
        let dressed = self.ports.task.dress(&self.settings_title_carried(), icon);
        if let Err(e) = &dressed {
            tracing::warn!(error = %e, "Settings has no taskbar button of its own");
        }
        dressed.is_ok()
    }

    /// The window hid or goes: its button goes too.
    pub fn settings_undress(&self) {
        self.ports.task.undress(&self.settings_title_carried());
    }
}
