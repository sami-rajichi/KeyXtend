//! What `[shots]` must hold before a run starts, so a wrong entry never costs the owner a run.

use std::collections::BTreeSet;

use kx_mod_keyboard::{BoardSpec, Nav, geom};
use kx_theme::Themes;

use super::parts::mode_of;
use super::{At, Dictated, Kind, Lang, Lists, Placed, Scene, Shots, Wears, Zoom};
use crate::board;
use crate::shots::area::whole;
use crate::shots::keep::FAILED_END;
use crate::shots::place::Extra;
use crate::shots::shelf::ALL;
use crate::shots::shown;

mod mute;
mod popped;
mod scene;

use scene::Has;

/// The most colours a PNG's palette holds.
const PALETTE_MOST: usize = 256;
/// The fewest pixels to a page unit: one can still zoom into such a picture.
const SCALE_LEAST: f64 = 1.5;
/// What the ids of the round pad's own keys begin with.
const PAD: &str = "dpad.";
/// How far a number may be from a whole one to count as whole.
const NEAR: f64 = 1e-6;

/// Fails with `why` unless `ok`.
fn need(ok: bool, why: impl FnOnce() -> String) -> Result<(), String> {
    if ok { Ok(()) } else { Err(why()) }
}

/// Refuses a name that comes twice or that a file could not carry on every system.
fn names<'a>(what: &str, list: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for name in list {
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let fits = !name.is_empty() && name.chars().all(plain);
        need(fits, || {
            format!("shots: {what} {name:?} may hold only a-z, 0-9 and '-'")
        })?;
        need(seen.insert(name), || {
            format!("shots: {what} {name:?} comes twice")
        })?;
    }
    need(!seen.is_empty(), || format!("shots: no {what}"))
}

/// Refuses the name of a picture or a scene whose files could be taken for those of a scene that failed.
fn unfailed<'a>(mut list: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let name = list.find(|name| name.ends_with(FAILED_END));
    name.map_or(Ok(()), |name| {
        Err(format!(
            "shots: {name:?} ends in {FAILED_END:?}, as the files of a scene that failed do"
        ))
    })
}

/// True for shares that lie on the thing they are of.
fn on(at: At) -> bool {
    at.iter().all(|v| (0.0..=1.0).contains(v))
}

/// `v` is a whole number.
fn is_whole(v: f64) -> bool {
    (v - f64::from(whole(v))).abs() < NEAR
}

/// Refuses a zoom that draws nothing, places the keyboard past a share, wears what `themes` do not have, or asks for
/// Settings under its least width.
fn zoomed(z: &Zoom, themes: &Themes) -> Result<(), String> {
    let least = f64::from(themes.shape.settings.least_px[0]);
    let has = |w: &Wears| themes.find(&w.theme).is_some() && mode_of(&w.mode).is_some();
    need(z.wears.as_ref().is_none_or(has), || {
        format!("shots: zoom {}: no look {:?}", z.name, z.wears)
    })?;
    need(z.settings.is_none_or(|w| f64::from(w) >= least), || {
        format!(
            "shots: zoom {}: Settings is never under {least} units wide",
            z.name
        )
    })?;
    let ok = z.app > 0.0 && z.keyboard > 0.0 && on([z.across; 2]);
    need(ok, || {
        format!(
            "shots: zoom {}: app and keyboard must be above 0, across 0 to 1",
            z.name
        )
    })
}

impl Shots {
    /// Refuses a table that a run could not play to its end with the shipped `themes`.
    pub fn check(&self, themes: &Themes) -> Result<(), String> {
        self.numbers()?;
        self.zoom.iter().try_for_each(|z| zoomed(z, themes))?;
        names("look", self.look.iter().map(|l| l.name.as_str()))?;
        names("language", self.lang.iter().map(|l| l.name.as_str()))?;
        names("zoom", self.zoom.iter().map(|z| z.name.as_str()))?;
        let scenes = || self.scene.iter().map(|s| s.name.as_str());
        let stills = self.scene.iter().flat_map(|s| &s.still);
        let pictures = || self.names().chain(stills.clone().map(|s| s.name.as_str()));
        names("scene", scenes())?;
        names("shot", pictures())?;
        unfailed(scenes().chain(pictures()))?;
        self.looks(themes)?;
        self.told()?;
        self.lang.iter().try_for_each(|lang| self.words(lang))?;
        let spec = BoardSpec::shipped().map_err(|e| format!("the product's board: {e}"))?;
        let extra = (&spec, &geom::board(&spec, 0.0, 1.0));
        let extra = Extra::new(extra, &themes.shape, &self.app.settings)?;
        // The round pad scrolls what the pose gives it, never a program's page.
        let pad = extra.ids().filter(|id| id.starts_with(PAD));
        let quiet = board::quiet()?.into_iter().chain(pad.map(str::to_string));
        let has = Has {
            keys: board::ids()?
                .into_iter()
                .chain(extra.ids().map(str::to_string))
                .chain(shown::keys()?)
                .collect(),
            quiet: quiet.collect(),
            erase: board::nav_key(Nav::Erase)?,
            reads: self.reads(),
            rows: self.lang.iter().map(|l| l.menu.len()).min().unwrap_or(0),
            aside: self.aside.clone(),
        };
        self.scene.iter().try_for_each(|s| {
            let zoom = self
                .zoom_of(s)
                .ok_or_else(|| format!("no zoom {:?}", s.zoom));
            zoom.and_then(|z| s.check(z, &has, self.fade))
                .map_err(|e| format!("shots: scene {}: {e}", s.name))
        })
    }

    /// Refuses made-up lists and texts that the test build could not show.
    fn told(&self) -> Result<(), String> {
        let mut made = self.made.values().flat_map(|all| all.values());
        let mut said = self.said.values();
        made.try_for_each(Lists::check)
            .and_then(|()| said.try_for_each(Dictated::check))
            .map_err(|e| format!("shots: {e}"))
    }

    /// Refuses a wait, size or count of 0, and a palette larger than a PNG holds.
    fn numbers(&self) -> Result<(), String> {
        let t = &self.time;
        let waits = [
            t.settle_ms,
            t.settle_max_ms,
            t.go_ms,
            t.step_ms,
            t.gap_ms,
            t.let_go_max_ms,
            t.clear_ms,
            t.clear_max_ms,
            t.layer_max_ms,
            t.until_max_ms,
            t.lang_max_ms,
            t.copy_ms,
            t.again_ms,
        ];
        need(!waits.contains(&0) && t.tries > 0 && t.lost > 0, || {
            "shots.time: every wait, tries and lost must be above 0".into()
        })?;
        let (settle, clear) = (t.settle_max_ms > t.settle_ms, t.clear_max_ms > t.clear_ms);
        need(settle && clear, || {
            "shots.time: a longest wait must be above its rest".into()
        })?;
        need(self.film.max_mb > 0 && self.note.scale > 0.0, || {
            "shots.film.max_mb and shots.note.scale must be above 0".into()
        })?;
        need(self.fade >= 0.0 && self.contrast >= 1.0, || {
            "shots.fade must not be below 0, nor shots.contrast below 1".into()
        })?;
        need((0.0..=self.fade).contains(&self.unseen), || {
            "shots.unseen must lie between 0 and shots.fade".into()
        })?;
        need(on([self.film.shown; 2]) && self.film.shown > 0.0, || {
            "shots.film.shown must be above 0 and at most 1".into()
        })?;
        let most = self.palette.most;
        need((2..=PALETTE_MOST).contains(&most), || {
            format!("shots.palette.most must be 2 to {PALETTE_MOST}")
        })
    }

    /// The names that a cut's own places may have: each language's, alone and with each look's.
    fn reads(&self) -> Vec<String> {
        let looks = || self.look.iter().map(|l| l.name.as_str());
        let mut all = Vec::new();
        for lang in self.lang.iter().map(|l| &l.name) {
            all.push(lang.clone());
            all.extend(looks().map(|look| format!("{lang} {look}")));
        }
        all
    }

    /// Refuses a look whose theme, mode or ink the product does not ship.
    fn looks(&self, themes: &Themes) -> Result<(), String> {
        for l in &self.look {
            let theme = themes
                .find(&l.theme)
                .ok_or_else(|| format!("shots: look {}: no theme {:?}", l.name, l.theme))?;
            need(theme.palette(l.mode()?).get(&l.ink).is_some(), || {
                format!("shots: look {}: no token {:?}", l.name, l.ink)
            })?;
        }
        Ok(())
    }

    /// Refuses a language without its font, its menu or a word that a scene's desk needs.
    fn words(&self, lang: &Lang) -> Result<(), String> {
        let name = &lang.name;
        need(name != ALL, || {
            format!("shots: language {name}: that name stands for every language")
        })?;
        need(self.font.contains_key(&lang.font), || {
            format!("shots: language {name}: no font {:?}", lang.font)
        })?;
        need(!lang.menu.is_empty() && !lang.note.is_empty(), || {
            format!("shots: language {name}: no menu, or no note on how to end a run")
        })?;
        let mut told = self.scene.iter().flat_map(Scene::told);
        let untold = told.find(|word| !lang.words.contains_key(*word));
        need(untold.is_none(), || {
            format!("shots: language {name}: no text {untold:?} to tell or to mark")
        })?;
        self.lists(name)?;
        let dictates = self.scene.iter().any(Scene::dictates);
        need(!dictates || self.said.contains_key(name), || {
            format!("shots: language {name}: nothing said for Dictation")
        })?;
        let named = |p: &&Placed| !p.bare && p.kind != Kind::Letter;
        let mut things = self.scene.iter().flat_map(|s| &s.desk).filter(named);
        let missing = things.find(|p| !lang.words.contains_key(&p.name));
        missing.map_or(Ok(()), |p| {
            Err(format!("shots: language {name}: no word {:?}", p.name))
        })
    }

    /// Refuses a scene whose made-up lists the language `name` lacks, or hold no login for it to type.
    fn lists(&self, name: &str) -> Result<(), String> {
        self.scene.iter().try_for_each(|scene| {
            let own = scene.pose.lists.as_ref();
            let of = |list: &String| self.made.get(list).and_then(|all| all.get(name));
            need(own.is_none_or(|list| of(list).is_some()), || {
                format!("shots: language {name}: no made-up lists {own:?}")
            })?;
            let login = own
                .and_then(of)
                .is_some_and(|lists| !lists.logins.is_empty());
            need(login || !scene.logs_in(), || {
                format!(
                    "shots: language {name}: scene {} has no login to type",
                    scene.name
                )
            })
        })
    }
}
