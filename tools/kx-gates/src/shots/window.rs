//! The test build's Settings window by the product's own numbers: which parts it has by their UI Automation ids, where
//! each lies on the page that shows, and what a click there opens.

use kx_module_api::page::{Control, Section};
use kx_module_api::ports::{Point, Rect};
use kx_theme::SettingsShape;

use super::area::{self, whole};

mod choices;
mod pages;
mod words;

use choices::THEMES;
pub use pages::Stand;
use pages::{FEATURES, LISTED, PARTS};
pub use words::Words;

/// The ids' groups, as kx-ui's `SetNames.qml` has them: an id is its group, a dot and its part.
const RAIL: &str = "settings.rail";
const HEAD: &str = "settings.head";
const FOOT: &str = "settings.foot";
const ROW: &str = "settings.row";
const THEME: &str = "settings.theme";
/// The header's buttons from the right, and the page heading's one.
const HEADS: [&str; 3] = ["close", "minimise", "grip"];
const ADVANCED: &str = "advanced";
/// The pager's buttons from the left.
const TURNS: [&str; 2] = ["previous", "next"];

/// The part of `id` after `group` and its dot.
fn after<'a>(id: &'a str, group: &str) -> Option<&'a str> {
    id.strip_prefix(group)?.strip_prefix('.')
}

/// The sections' names, from the top of the list.
fn sections() -> impl Iterator<Item = String> {
    let name = |s: &Section| toml::Value::try_from(s).ok()?.as_str().map(str::to_string);
    Section::ALL
        .iter()
        .filter_map(name)
        .collect::<Vec<_>>()
        .into_iter()
}

/// The ids of the pager's buttons, from the left.
pub fn pager() -> [String; 2] {
    TURNS.map(|part| format!("{FOOT}.{part}"))
}

/// The id of the first line of the list beside the page.
pub fn list() -> Option<String> {
    sections().next().map(|name| format!("{RAIL}.{name}"))
}

/// The feature whose row on the features page is `row`, an owner and a key.
fn feature(row: &str) -> Option<&str> {
    let id = row.strip_prefix(FEATURES)?.strip_prefix('.')?;
    LISTED.contains(&id).then_some(id)
}

/// The row `id` has a switch while Settings stands at `on`, as every feature's and every part of the keyboard has.
fn switch(id: &str, on: &Stand) -> bool {
    let row = after(id, ROW).unwrap_or_default();
    let control = pages::row(row).map(|r| &r.control);
    on.parts() || feature(row).is_some() || matches!(control, Some(Control::Switch))
}

/// Refuses an `id` that no part of Settings carries.
pub fn known(id: &str) -> Result<(), String> {
    let section = |s: &str| sections().any(|have| have == s);
    let is = after(id, RAIL).is_some_and(section)
        || after(id, HEAD).is_some_and(|p| p == ADVANCED || HEADS.contains(&p))
        || after(id, FOOT).is_some_and(|p| TURNS.contains(&p))
        || after(id, THEME).is_some_and(|t| THEMES.contains(&t))
        || after(id, ROW)
            .is_some_and(|r| pages::row(r).is_some() || PARTS.contains(&r) || feature(r).is_some());
    is.then_some(())
        .ok_or_else(|| format!("Settings has no part {id:?}"))
}

/// Refuses a part on which a click would act outside the test build.
pub fn stays(id: &str) -> Result<(), String> {
    after(id, ROW).map_or(Ok(()), pages::stays)
}

/// The window on the screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    shape: SettingsShape,
    /// Its width and height in units.
    pub size: [f64; 2],
    /// Its box.
    pub at: Rect,
    /// Pixels to a unit.
    scale: f64,
}

impl Window {
    /// The window of `shape`, `wide` units wide, `gap` units from the upper right corner of `work`, at `scale` pixels to a
    /// unit.
    pub fn new(shape: &SettingsShape, wide: u32, work: Rect, gap: f64, scale: f64) -> Self {
        let px = |units: f64| whole(units * scale);
        let size = [f64::from(wide), f64::from(shape.size_px[1])];
        let [w, h] = size.map(px);
        Self {
            size,
            at: area::rect(work.x + work.w - w - px(gap), work.y + px(gap), w, h),
            shape: shape.clone(),
            scale,
        }
    }

    /// The product would open it smaller on `work`, as it keeps `[settings] edge_px` free at each side.
    pub fn cut(&self, work: Rect) -> bool {
        let edge = 2.0 * f64::from(self.shape.edge_px);
        let room = [work.w, work.h].map(|v| (f64::from(v) / self.scale - edge).floor());
        self.size.iter().zip(room).any(|(want, room)| *want > room)
    }

    /// The box `[left, top, width, height]` in units from its corner, on the screen.
    pub fn on(&self, units: [f64; 4]) -> Rect {
        let [x, y, w, h] = units.map(|v| whole(v * self.scale));
        area::moved(area::rect(x, y, w, h), self.at.x, self.at.y)
    }

    /// The page beside the list: its left edge and its width, in units.
    fn page(&self) -> [f64; 2] {
        let ([gap, pad], rail) = (
            self.shape.body_px.map(f64::from),
            f64::from(self.shape.rail_px[0]),
        );
        let left = pad + rail + gap;
        [left, self.size[0] - left - pad]
    }

    /// Where the part `id` lies while it stands at `on`; none for one that does not show there. Advanced is as wide as
    /// without its word.
    pub fn part(&self, id: &str, on: &Stand) -> Option<Rect> {
        let units = if let Some(section) = after(id, RAIL) {
            self.line(sections().position(|s| s == section)?)
        } else if let Some(part) = after(id, FOOT) {
            self.turn(TURNS.iter().position(|t| *t == part)?)
        } else if let Some(part) = after(id, HEAD) {
            self.head(part, on)?
        } else if let Some(theme) = after(id, THEME) {
            self.theme(THEMES.iter().position(|t| *t == theme)?, on)?
        } else {
            let (row, shown) = (after(id, ROW)?, on.rows(self.span()));
            let (_, slot) = shown.iter().find(|(id, _)| id == row)?;
            self.high(*slot, on)
        };
        Some(self.on(units))
    }

    /// The slots a choice's cards take.
    fn span(&self) -> usize {
        self.shape.cards.span.into()
    }

    /// The row that begins at `slot`, in units.
    fn row(&self, slot: usize) -> [f64; 4] {
        let ([left, wide], pg) = (self.page(), &self.shape.page);
        let top = f64::from(self.shape.head_px + pg.head_px[0]);
        let [high, gap] = pg.slot_px.map(f64::from);
        let down = f64::from(area::coord(slot)) * (high + gap);
        [left, top + down, wide, high]
    }

    /// The row that begins at `slot` as high as the page at `on` has its rows, in units: the parts of the keyboard leave
    /// room for their preview.
    fn high(&self, slot: usize, on: &Stand) -> [f64; 4] {
        let [left, top, wide, high] = self.row(slot);
        if !on.parts() {
            return [left, top, wide, high];
        }
        let short = f64::from(self.shape.preview.row_px);
        let up = f64::from(area::coord(slot)) * (high - short);
        [left, top - up, wide, short]
    }

    /// Does what a click at `at` does while it stands at `on`: opens a section, its Advanced page, another page or what a
    /// row opens. Refused on a row where it would act outside the test build.
    pub fn click(&self, on: &mut Stand, at: Point) -> Result<(), String> {
        let (now, span) = (*on, self.span());
        let hit = |id: String| self.part(&id, &now).is_some_and(|r| area::over(r, at));
        for (section, name) in Section::ALL.into_iter().zip(sections()) {
            if hit(format!("{RAIL}.{name}")) {
                *on = Stand::at(section);
            }
        }
        for (n, part) in TURNS.iter().enumerate() {
            if hit(format!("{FOOT}.{part}")) {
                on.turn(n > 0, span);
            }
        }
        if hit(format!("{HEAD}.{ADVANCED}")) {
            *on = Stand {
                advanced: true,
                page: 0,
                ..now
            };
        }
        let mut rows = now.rows(span).into_iter();
        if let Some((id, _)) = rows.find(|(id, _)| hit(format!("{ROW}.{id}"))) {
            pages::stays(&id)?;
            on.open(&id);
        }
        Ok(())
    }

    /// Line `n` of the list, in units.
    fn line(&self, n: usize) -> [f64; 4] {
        let [wide, gap, _] = self.shape.rail_px.map(f64::from);
        let (pad, top) = (
            f64::from(self.shape.body_px[1]),
            f64::from(self.shape.head_px),
        );
        let count = f64::from(area::coord(Section::ALL.len()));
        let high = (self.size[1] - top - pad - (count - 1.0) * gap) / count;
        [
            pad,
            top + f64::from(area::coord(n)) * (high + gap),
            wide,
            high,
        ]
    }

    /// Button `n` of the pager, in units.
    fn turn(&self, n: usize) -> [f64; 4] {
        let pg = &self.shape.page;
        let ([w, h, _, gap], number) = (pg.pager_px.map(f64::from), f64::from(pg.number_px[0]));
        let ([left, wide], [foot, over, _]) = (self.page(), pg.foot_px.map(f64::from));
        let top = self.size[1] - f64::from(self.shape.body_px[1]) - foot + over;
        let from = left + (wide - 2.0 * w - number - 2.0 * gap) / 2.0;
        let step = w + number + 2.0 * gap;
        [
            from + f64::from(area::coord(n)) * step,
            top + (foot - over - h) / 2.0,
            w,
            h,
        ]
    }

    /// A button of the header, or Advanced over a section's main page that has more, in units.
    fn head(&self, part: &str, on: &Stand) -> Option<[f64; 4]> {
        let (s, pg) = (&self.shape, &self.shape.page);
        let top = f64::from(s.head_px);
        if part == ADVANCED {
            let more = Stand {
                advanced: true,
                page: 0,
                ..*on
            };
            if on.advanced || on.sub.is_some() || more.rows(self.span()).is_empty() {
                return None;
            }
            let [high, start, end, gap, _, icon] = pg.button_px.map(f64::from);
            // The heading's height counts the room under it, where the button does not stand.
            let ([left, wide], room) = (self.page(), f64::from(pg.head_px[0] - pg.head_px[1]));
            let w = start + icon + gap + end;
            return Some([left + wide - w, top + (room - high) / 2.0, w, high]);
        }
        let n = HEADS.iter().position(|h| *h == part)?;
        let ([w, h, _], gap) = (s.button_px.map(f64::from), f64::from(s.head_gap_px));
        let right = self.size[0] - f64::from(s.head_pad_px[1]);
        let from = right - w - f64::from(area::coord(n)) * (w + gap);
        Some([from, (top - h) / 2.0, w, h])
    }

    /// Button `n` of the row `id`: a number has less at the left of its value and more at its right.
    pub fn button(&self, id: &str, n: usize, on: &Stand) -> Option<Rect> {
        let all = self.buttons(id, on)?;
        if switch(id, on) {
            return (n == 0).then_some(all);
        }
        let left = if n == 0 { all.x } else { all.x + all.w - all.h };
        Some(area::rect(left, all.y, all.h, all.h))
    }

    /// The room between the first button of the row `id` and its last, where a number stands.
    pub fn between(&self, id: &str, on: &Stand) -> Option<Rect> {
        let [less, more] = [0, 1].map(|n| self.button(id, n, on));
        Some(area::between(less?, more?))
    }

    /// The box around the buttons of the row `id`: a switch with its word, else as a number's row has them.
    pub fn buttons(&self, id: &str, on: &Stand) -> Option<Rect> {
        let (row, c) = (self.part(id, on)?, &self.shape.controls);
        let px = |units: f32| whole(f64::from(units) * self.scale);
        let (w, h) = if switch(id, on) {
            let [word, _, gap] = c.switch_px;
            (word + gap + c.track_px[0], c.track_px[1])
        } else {
            (
                2.0 * (c.step_px[0] + c.step_px[2]) + c.well_px[0],
                c.step_px[0],
            )
        };
        let (w, h) = (px(w), px(h));
        let left = row.x + row.w - px(self.shape.page.row_px[1]) - w;
        Some(area::rect(left, row.y + (row.h - h) / 2, w, h))
    }
}

#[cfg(test)]
mod tests;
