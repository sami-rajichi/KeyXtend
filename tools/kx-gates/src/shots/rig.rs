//! All that the scenes of one zoom are played with, on the screen and in the rehearsal alike: where everything goes, the
//! desk with its fonts, the ring's sizes and times, and the pointers.

use std::path::Path;

use kx_module_api::ports::Rect;
use kx_platform::ui::SysLook;
use kx_theme::{Look, Rgba, Themes};

use super::compose::{Played, area_of};
use super::desk::{Desk, Sizes};
use super::film::Film;
use super::letters::{Letters, gdi::Book};
use super::moment::Speeds;
use super::note::{Note, Said};
use super::place::{Place, Screen, live::primary};
use super::play::Take;
use super::pointer::{Sprites, live};
use super::ring::Ring;
use super::table::{Lang, Reads, Scene, Shots, Spot, Zoom};
use super::window::Words;
use super::{area, run};

/// What stays the same in every zoom.
#[derive(Clone, Copy)]
pub struct Set<'a> {
    /// The settings files' folder.
    pub dir: &'a Path,
    /// The table.
    pub table: &'a Shots,
    /// The shipped themes.
    pub themes: &'a Themes,
    /// The screen.
    pub screen: Screen,
    /// The pointer's side in units, as Windows is set.
    pub pointer_px: u32,
    /// Where the line stands that says how to end a run.
    pub note: Rect,
}

/// This PC as a run finds it, with what every zoom shares.
pub struct Here<'a> {
    dir: &'a Path,
    table: &'a Shots,
    /// The shipped themes.
    pub themes: Themes,
    /// The screen.
    pub screen: Screen,
    /// The pointer's side in units.
    pub pointer_px: u32,
    /// How to end the run.
    pub note: Note,
}

impl<'a> Here<'a> {
    /// Reads the screen and the themes for `table`, whose files lie from `dir`, with Windows set as `system` says.
    pub fn read(dir: &'a Path, table: &'a Shots, system: &SysLook) -> Result<Self, String> {
        let screen = primary()?;
        Ok(Self {
            dir,
            table,
            themes: Themes::shipped().map_err(|e| format!("the shipped themes: {e}"))?,
            screen,
            pointer_px: system.pointer_px,
            note: note(dir, table, screen.all)?,
        })
    }

    /// It for the zooms.
    pub fn set(&self) -> Set<'_> {
        Set {
            dir: self.dir,
            table: self.table,
            themes: &self.themes,
            screen: self.screen,
            pointer_px: self.pointer_px,
            note: self.note.area(),
        }
    }
}

/// One zoom's.
pub struct Rig<'a> {
    /// What every zoom shares.
    pub set: Set<'a>,
    /// Where everything goes.
    pub place: Place,
    /// The ring's sizes.
    pub ring: Ring,
    /// The app's own times.
    pub speeds: Speeds,
    /// The pointers, as large as the app is drawn.
    pub pointers: Sprites,
    /// Pixels a measured box may be off: the table's, or a unit of the app when that is more, as its windows are whole
    /// units wide and high.
    pub off_by: i32,
}

/// The font of `lang` as `table` sets it from the folder `dir`, at `scale` pixels to a unit.
fn book(dir: &Path, table: &Shots, lang: &Lang, scale: f64) -> Result<Book, String> {
    let font = table.font.get(&lang.font).ok_or("no such font")?;
    let px = area::whole(f64::from(font.px) * scale);
    Book::new(&dir.join(&font.file), &font.family, px, lang.rtl())
}

/// How to end the run, in every language of `table`, where the table puts it on `screen`; its fonts lie from `dir`.
pub fn note(dir: &Path, table: &Shots, screen: Rect) -> Result<Note, String> {
    let set = |lang| book(dir, table, lang, table.note.scale);
    let books: Vec<Book> = table.lang.iter().map(set).collect::<Result<_, _>>()?;
    let lines = table.lang.iter().zip(&books);
    let lines: Vec<Said> = lines
        .map(|(lang, book)| (&*lang.note, book as &dyn Letters, lang.rtl()))
        .collect();
    Note::new(screen, table.note.at, &lines)
}

impl<'a> Rig<'a> {
    /// The one of `zoom`; refused when it does not fit the screen.
    pub fn new(set: Set<'a>, zoom: &Zoom) -> Result<Self, String> {
        let place = Place::new(set.table, zoom, set.themes, set.screen)?;
        let grow = f64::from(set.pointer_px) / f64::from(SysLook::POINTER_PX);
        let ring = Ring::of(set.themes, grow)?;
        let mouse = run::mouse(set.table)?;
        Ok(Self {
            speeds: ring.speeds(f64::from(mouse.ring_after_ms), f64::from(mouse.hold_ms)),
            off_by: set.table.app.off_by.max(area::whole(place.app.ceil())),
            pointers: live::sprites(area::whole(f64::from(set.pointer_px) * place.app))?,
            set,
            place,
            ring,
        })
    }

    /// The font of the desk's words in `lang`.
    pub fn book(&self, lang: &Lang) -> Result<Book, String> {
        book(self.set.dir, self.set.table, lang, self.place.app)
    }

    /// The font of the badge's word in `lang`: the app's own is the book's.
    pub fn badge_book(&self, lang: &Lang) -> Result<Book, String> {
        let font = self.set.table.font.get(&lang.font).ok_or("no such font")?;
        let (file, px) = (
            self.set.dir.join(&font.file),
            self.ring.word_px(self.place.app),
        );
        Book::weighted(
            &file,
            &font.family,
            (px, self.ring.weight.into()),
            lang.rtl(),
        )
    }

    /// The words of Settings in `lang` and `look`, in a zoom that opens it.
    pub fn words(&self, look: &Look, lang: &Lang) -> Result<Option<Words>, String> {
        if self.place.settings.is_none() {
            return Ok(None);
        }
        let fonts = self.set.dir.join(&self.set.table.window.fonts);
        Words::new(&self.set.themes.shape.settings, look, lang, &fonts).map(Some)
    }

    /// The desk of `scene` in `lang` as `letters` set its words, and whether it is mirrored.
    pub fn desk(
        &self,
        scene: &Scene,
        lang: &Lang,
        letters: &dyn Letters,
    ) -> Result<(Desk, bool), String> {
        let sizes = Sizes {
            units: self.set.table.desk.clone(),
            scale: self.place.app,
        };
        let rtl = lang.rtl() && !scene.once();
        let desk = Desk::new(sizes, self.place.room, &scene.desk, (lang, rtl), letters)?;
        Ok((desk, rtl))
    }

    /// The box that `scene` copies around `thing`, or around where its window will open; refused when it goes past the
    /// screen, meets the line that says how to end a run, or lies in the keyboard's shadow while it goes by something else.
    pub fn area(&self, scene: &Scene, thing: Option<Rect>, reads: Reads) -> Result<Rect, String> {
        let spot = scene.area.spot();
        let ahead = match spot {
            _ if spot.bubble() => Some(self.place.bubble()),
            Spot::Window(_) => self.place.settings.as_ref().map(|w| w.at),
            _ => None,
        };
        let thing = thing.or(ahead);
        let thing = thing.ok_or("what its box goes by does not show")?;
        let area = area_of(scene, thing, self.place.app, reads);
        let shaded = area::meet(area, self.place.shaded).is_some();
        if !area::holds(self.set.screen.all, area) {
            Err(format!("its box {area:?} goes past the screen"))
        } else if area::meet(self.set.note, area).is_some() {
            Err(format!(
                "its box {area:?} meets the line that says how to end the run"
            ))
        } else if shaded && (spot.on_desk() || spot.of_panel()) && !spot.bubble() {
            // The keyboard is away while its bubble shows.
            Err(format!("its box {area:?} meets the keyboard or its shadow"))
        } else {
            Ok(area)
        }
    }

    /// A scene as it was played here as `reads` says on the page's `ground`, with all that its pictures need.
    pub fn played<'p>(
        &'p self,
        film: &'p Film,
        take: &'p Take,
        desks: &'p [(i64, Desk)],
        (reads, ground): (Reads<'p>, Rgba),
    ) -> Played<'p> {
        let table = self.set.table;
        Played {
            film,
            take,
            desks,
            speeds: self.speeds,
            ring: self.ring,
            pointers: &self.pointers,
            app: self.place.app,
            gap_ms: table.time.gap_ms,
            reads,
            shown: table.film.shown,
            off_by: self.off_by,
            doubt: 0,
            fade: table.fade,
            unseen: table.unseen,
            contrast: table.contrast,
            stands: &self.place,
            ground,
            out: table.aside.out,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::shots::place::tests::SCREEN;
    use crate::shots::table::tests::shipped;

    /// The rig of the shipped zoom `zoom` on a common screen, the note where a run has it. It is never let go, so any
    /// test can hold on to it.
    pub fn rig(zoom: &str) -> &'static Rig<'static> {
        let table: &Shots = Box::leak(Box::new(shipped()));
        let themes = Box::leak(Box::new(Themes::shipped().expect("themes")));
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let set = Set {
            dir,
            table,
            themes,
            screen: SCREEN,
            pointer_px: SysLook::POINTER_PX,
            note: note(dir, table, SCREEN.all).expect("set").area(),
        };
        let zoom = table.zoom.iter().find(|z| z.name == zoom);
        let rig = Rig::new(set, zoom.expect("a zoom")).expect("fits");
        Box::leak(Box::new(rig))
    }

    #[test]
    fn a_box_past_the_screen_over_the_note_or_in_the_keyboards_shadow_is_refused() {
        let rig = rig("carry");
        let scene = rig.set.table.scene.iter().find(|s| s.name == "files");
        let scene = scene.expect("the scene");
        let why = |x, y| {
            let thing = area::rect(x, y, 102, 126);
            rig.area(scene, Some(thing), Reads::day("en", false))
                .err()
                .unwrap_or_default()
        };
        assert_eq!(why(900, 160), "");
        assert!(why(1800, 160).contains("past the screen"));
        assert!(
            why(100, 80).contains("how to end the run"),
            "{:?}",
            rig.set.note
        );
        assert!(why(900, 420).contains("shadow"));
        assert!(
            rig.area(scene, None, Reads::day("en", false)).is_err(),
            "nothing to go by"
        );
    }

    #[test]
    fn a_measured_box_may_be_a_unit_of_the_app_off_where_that_is_more_than_the_tables() {
        let off = |zoom| rig(zoom).off_by;
        assert_eq!((off("board"), off("carry"), off("ring")), (3, 3, 4));
        let plate = rig("ring").place.keyboard;
        let short = Rect {
            h: plate.h - 4,
            ..plate
        };
        let told = crate::shots::measure::told(Some(short), Some(plate), off("ring"));
        assert_eq!(told["true"], serde_json::json!(true));
    }

    #[test]
    fn settings_is_copied_where_it_will_open() {
        let rig = rig("panel");
        let scene = rig.set.table.scene.iter().find(|s| s.name == "settings");
        let area = rig
            .area(scene.expect("the scene"), None, Reads::day("en", false))
            .expect("a box");
        let window = rig.place.settings.as_ref().expect("Settings").at;
        assert!(area::holds(area, window), "{area:?} {window:?}");
        let left = (window.x - area.x, area.x + area.w - window.x - window.w);
        assert_eq!(
            (left, area.y, window.y),
            ((1, 2), 0, 7),
            "with the ground around it"
        );
    }

    #[test]
    fn the_desk_of_a_scene_for_every_language_is_never_mirrored() {
        let rig = rig("carry");
        let scene = |name: &str| {
            let mut all = rig.set.table.scene.iter();
            all.find(|s| s.name == name).expect("the scene").clone()
        };
        let arabic = &rig.set.table.lang[2];
        let mirrored = |scene: &Scene| {
            let book = rig.book(arabic).expect("a font");
            rig.desk(scene, arabic, &book).expect("a desk").1
        };
        assert!(mirrored(&scene("carry")) && !mirrored(&scene("dropped")));
    }
}
