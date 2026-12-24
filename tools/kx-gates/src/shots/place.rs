//! Where the test build's windows go in each zoom and with which settings it starts: every key that a scene uses lies on
//! the screen, and neither the taskbar nor the screen's edge comes into a picture.

use std::collections::BTreeMap;
use std::path::Path;

use kx_mod_keyboard::geom::{Board, board};
use kx_mod_keyboard::{BoardSpec, ID as KEYBOARD};
use kx_module_api::ports::{BASE_DPI, Rect};
use kx_theme::Themes;
use toml::Table;

use super::area::{self, whole};
use super::shown::Units;
use super::table::{Look, Scene, Shots, Spot, Zoom};
use super::window::Window;

mod extra;
mod heard;
pub mod live;
mod popped;

pub use extra::{Extra, STOP};
use popped::Gaps;

/// The settings section of the app's looks.
const UI: &str = "ui";

/// The primary screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// All of it.
    pub all: Rect,
    /// Without the taskbar.
    pub work: Rect,
    /// Its scale, `BASE_DPI` at 100 %.
    pub dpi: u32,
}

/// Where everything goes in one zoom, in physical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// How much larger than usual the test build is drawn, in percent.
    pub percent: u32,
    /// Pixels to a unit of the app, as that percent draws it on this screen.
    pub app: f64,
    /// The keyboard's window, its resize corner included.
    pub keyboard: Rect,
    /// The Settings window, in a zoom that opens it.
    pub settings: Option<Window>,
    /// The keyboard with its shadow around it.
    pub shaded: Rect,
    /// The room above that, where the desk's things lie.
    pub room: Rect,
    /// The board at size 1, in units, and what is on it besides its keys.
    board: Board,
    extra: Extra,
    /// The keyboard's own size.
    size: f64,
    /// The screen as the test build hears of it, and what a window that comes up keeps from things.
    heard: Screen,
    gaps: Gaps,
}

/// The percent of its usual size that draws the test build as `zoom` asks on `screen`; refused when it does not go so far.
fn percent(shots: &Shots, zoom: &Zoom, screen: Screen) -> Result<u32, String> {
    let own = f64::from(screen.dpi) / f64::from(BASE_DPI);
    let percent = u32::try_from(whole(zoom.app / own * 100.0)).unwrap_or(0);
    let [lowest, highest] = shots.app.scales;
    if (lowest..=highest).contains(&percent) {
        return Ok(percent);
    }
    Err(format!(
        "the test build would have to be drawn at {percent} % of its size and takes {lowest} to {highest}: set the screen \
         to {} % or less",
        whole(zoom.app * 100.0)
    ))
}

impl Place {
    /// The place on `screen` for the shipped board in `zoom`; refused when Settings or a key its scenes use would not fit, or
    /// the product would not leave them there.
    pub fn new(
        shots: &Shots,
        zoom: &Zoom,
        themes: &Themes,
        screen: Screen,
    ) -> Result<Self, String> {
        let spec = BoardSpec::shipped().map_err(|e| format!("the product's board: {e}"))?;
        let spec = spec.shown(zoom.side);
        let board = board(&spec, 0.0, 1.0);
        let percent = percent(shots, zoom, screen)?;
        let app = f64::from(screen.dpi) / f64::from(BASE_DPI) * f64::from(percent) / 100.0;
        let over = f64::from(themes.shape.extra.corner_px[0]) / 2.0;
        let px = |units: f64| whole(units * zoom.keyboard * app);
        let (w, h) = (px(board.plate.w + over), px(board.plate.h + over));
        let work = screen.work;
        let x = work.x + whole(f64::from((work.w - w).max(0)) * zoom.across);
        let y = work.y + work.h - h - whole(zoom.lift * app);
        let keyboard = area::rect(x, y, w, h);
        let shaded = area::grown(keyboard, px(shots.app.shade));
        let high = shaded.y - screen.all.y;
        let place = Self {
            percent,
            app,
            keyboard,
            shaded,
            settings: zoom
                .settings
                .map(|wide| Window::new(&themes.shape.settings, wide, work, shots.window.gap, app)),
            room: area::rect(screen.all.x, screen.all.y, screen.all.w, high),
            extra: Extra::new((&spec, &board), &themes.shape, &shots.app.settings)?,
            board,
            size: zoom.keyboard,
            heard: heard::told(screen, percent),
            gaps: Gaps::new(&themes.shape),
        };
        place.fits(shots, zoom, work)?;
        let keeps = place.keeps(over);
        keeps.map_err(|why| format!("zoom {}: {why}", zoom.name))?;
        Ok(place)
    }

    /// Refuses a place where a key that a scene of `zoom` uses, a keyboard shown whole, or Settings would not lie on `work`.
    fn fits(&self, shots: &Shots, zoom: &Zoom, work: Rect) -> Result<(), String> {
        let scenes = || shots.scene.iter().filter(|s| s.zoom == zoom.name);
        let whole = |s: &Scene, spot: &Spot| *spot != Spot::Keyboard || !s.hangs();
        let named = scenes().flat_map(|s| s.app_spots().into_iter().filter(|spot| whole(s, spot)));
        let used = scenes().flat_map(Scene::keys).map(|id| Spot::Id(id.into()));
        for (spot, at) in self.parts(named.chain(used), 0.0) {
            if !at.is_none_or(|r| area::holds(work, r)) {
                return Err(format!(
                    "zoom {}: {spot:?} would lie past the screen's {} x {} pixels: {at:?}",
                    zoom.name, work.w, work.h
                ));
            }
        }
        let window = self.settings.as_ref().map(|w| w.at);
        let off = |w: &Rect| !area::holds(work, *w) || area::meet(*w, self.shaded).is_some();
        match window.filter(off) {
            Some(w) => Err(format!(
                "zoom {}: Settings at {w:?} does not fit beside the keyboard at {:?}",
                zoom.name, self.keyboard
            )),
            None => Ok(()),
        }
    }

    /// The test build's settings file in `zoom` on the ground of `look`: the table's own values, the look it wears there,
    /// and this place. Where Settings opens, its row of light or dark stands as when new, which `args` make the same look.
    pub fn settings(&self, shots: &Shots, zoom: &Zoom, look: &Look) -> Table {
        let mut all = shots.app.settings.clone();
        let mut put = |section: &str, key: &str, value: toml::Value| {
            let section = all.entry(section).or_insert_with(|| Table::new().into());
            if let Some(section) = section.as_table_mut() {
                section.insert(key.into(), value);
            }
        };
        for (section, own) in &zoom.own {
            for (key, value) in own.as_table().into_iter().flatten() {
                put(section, key, value.clone());
            }
        }
        let (theme, mode) = zoom.dress(look);
        put(UI, "theme", theme.into());
        put(UI, "mode", mode.into());
        if let Some(window) = &self.settings {
            put(UI, "mode", shots.window.mode.clone().into());
            put(UI, "settings_x", window.at.x.into());
            put(UI, "settings_y", window.at.y.into());
            put(UI, "settings_placed", true.into());
        }
        put(KEYBOARD.as_str(), "side", zoom.side.into());
        put(KEYBOARD.as_str(), "size", self.size.into());
        put(KEYBOARD.as_str(), "x", self.keyboard.x.into());
        put(KEYBOARD.as_str(), "y", self.keyboard.y.into());
        put(KEYBOARD.as_str(), "placed", true.into());
        all
    }

    /// What the test build is started with after its gate-only flag `sim`: its scale, no clipboard watch, that the system
    /// is as light or dark as `mode`, the file `pose` of what it hears of other programs, and how wide Settings opens in a
    /// zoom that opens it; refused when that path is no text.
    pub fn args(
        &self,
        shots: &Shots,
        (sim, mode): (&str, &str),
        pose: &Path,
    ) -> Result<Vec<String>, String> {
        let app = &shots.app;
        let percent = self.percent.to_string();
        let (scale, deaf, system) = (&*app.scale_flag, &*app.deaf_flag, &*app.system_flag);
        let pose = pose.to_str().ok_or("the test build's folder is no text")?;
        let args = [sim, scale, &percent, deaf, system, mode];
        let mut args = args.map(str::to_string).to_vec();
        args.extend([app.posed_flag.clone(), pose.to_string()]);
        if let Some(window) = &self.settings {
            let wide = whole(window.size[0]);
            args.extend([shots.window.width_flag.clone(), wide.to_string()]);
        }
        Ok(args)
    }

    /// The box on the screen of `at`, units from the corner of the keyboard at size 1.
    pub fn over(&self, at: Units) -> Rect {
        let [x, y, w, h] = at.map(|units| whole(units * self.size * self.app));
        area::moved(area::rect(x, y, w, h), self.keyboard.x, self.keyboard.y)
    }

    /// The whole box on the screen of `id`: a key's cap with `gap` units between caps at size 1, a button of the bar, the
    /// resize corner, or a key of the shortcuts layer where its page has it.
    pub fn key(&self, id: &str, gap: f64) -> Option<Rect> {
        let own = self.board.keys.iter().find(|k| k.id == id);
        let own = own.map(|k| k.cell.grow(-gap / 2.0));
        let at = own.or_else(|| self.extra.at(id, gap))?;
        Some(self.over([at.x, at.y, at.w, at.h]))
    }

    /// What the keyboard has besides the keys of its board.
    pub fn extra(&self) -> &Extra {
        &self.extra
    }

    /// Each key and the plate that `spots` name, once, with its box as `key` gives it; one the keyboard does not know has
    /// none.
    pub fn parts(
        &self,
        spots: impl Iterator<Item = Spot>,
        gap: f64,
    ) -> BTreeMap<Spot, Option<Rect>> {
        let each = spots.flat_map(|spot| match spot {
            Spot::All(ids) => ids.into_iter().map(Spot::Id).collect(),
            Spot::Share(share) => vec![Spot::Id(share.of)],
            other => vec![other],
        });
        let sized = each.filter_map(|spot| match &spot {
            Spot::Id(id) => Some((spot.clone(), self.key(id, gap))),
            Spot::Either(ids) => {
                let at = ids.iter().find_map(|id| self.key(id, gap));
                Some((spot, at))
            }
            Spot::Keyboard => Some((spot, Some(self.keyboard))),
            _ => None,
        });
        sized.collect()
    }
}

#[cfg(test)]
pub mod tests;
