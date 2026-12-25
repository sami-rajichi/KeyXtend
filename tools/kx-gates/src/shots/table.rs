//! `[shots]` of `kx-gates-shots.toml` with the scenes of its chapters' files: what to play, the pictures cut from that, and
//! every size, time and colour.
//! `check` refuses a table that a run could not play to its end.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Deserialize;

mod aside;
mod check;
mod crop;
mod lists;
mod once;
mod paper;
mod parts;
mod pose;
mod said;
mod snap;
mod spot;
mod steps;

pub use aside::{Aside, By, Free};
#[cfg(test)]
pub use crop::Page;
pub use crop::{Crop, Reads, Split};
pub use lists::Lists;
pub use parts::{
    At, Desk, Film, Font, Kind, Lang, Look, NotePlace, Palette, Placed, Pointed, Wears, Zoom,
};
pub use pose::{Paged, Pose, Strip};
pub use said::Dictated;
pub use snap::Snap;
pub use spot::{Side, Spot};
pub use steps::{Go, Into, Land, Moment, Note, Say, Step, Turn, Until};

/// `[shots]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shots {
    /// The page fades its pictures' edges over so many page units, so nothing one must read lies there.
    pub fade: f64,
    /// Of a word that lies only in the outermost of these, so many wide, nothing is seen.
    pub unseen: f64,
    /// The least contrast of the thin pointer over text with what lies under it.
    pub contrast: f64,
    /// The website's folder, from the settings files' folder.
    pub site: PathBuf,
    /// The pictures' folder under `site`, with forward slashes.
    pub pictures: String,
    /// The list of the pictures, under `site`.
    pub list: String,
    /// The waits.
    pub time: Times,
    /// What a film may take.
    pub film: Film,
    /// When a picture takes a palette.
    pub palette: Palette,
    /// How to end a run.
    pub note: NotePlace,
    /// The test build.
    pub app: App,
    /// Its Settings window.
    pub window: Window,
    /// How the desk is drawn.
    pub desk: Desk,
    /// How large the test build is drawn, each on a start of its own.
    pub zoom: Vec<Zoom>,
    /// The looks, in the order they are played.
    pub look: Vec<Look>,
    /// The languages, in the order they are played.
    pub lang: Vec<Lang>,
    /// The fonts, by the name a language gives.
    pub font: BTreeMap<String, Font>,
    /// The addresses that the test build knows from before, all made up, the last used first.
    #[serde(default)]
    pub known: Vec<String>,
    /// Where a mark lies that is no thing itself.
    #[serde(default)]
    pub aside: Aside,
    /// What the test build's own lists hold, by a name and the language.
    #[serde(default)]
    pub made: BTreeMap<String, BTreeMap<String, Lists>>,
    /// What the pictures of Dictation say, by the language.
    #[serde(default)]
    pub said: BTreeMap<String, Dictated>,
    /// The scenes, in the order they are played.
    pub scene: Vec<Scene>,
}

/// `[shots.time]`: the waits, in ms unless the name says otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Times {
    /// The box is at rest once no pixel in it changed for this long.
    pub settle_ms: u64,
    /// The longest wait for that.
    pub settle_max_ms: u64,
    /// One way of the pointer.
    pub go_ms: u64,
    /// The wait between two points on it.
    pub step_ms: u64,
    /// How long the film runs before a press.
    pub lead_ms: u64,
    /// The widest hole between two copies around a moment of a movement.
    pub gap_ms: u64,
    /// How often a scene is played before the run gives up.
    pub tries: u32,
    /// How many different scenes may fail one after another before the run ends.
    pub lost: usize,
    /// How long the tool tries to let the button go.
    pub let_go_max_ms: u64,
    /// How long only our own windows must lie in the box before the first copy.
    pub clear_ms: u64,
    /// The longest wait for that.
    pub clear_max_ms: u64,
    /// The longest wait for a notification or another of Windows' own layers to go.
    pub layer_max_ms: u64,
    /// The longest wait of an `until` step.
    pub until_max_ms: u64,
    /// The longest wait for the keyboard to name itself in a new language.
    pub lang_max_ms: u64,
    /// The longest wait for one new picture of the screen.
    pub copy_ms: u64,
    /// The wait before each click of an `again` step.
    pub again_ms: u64,
    /// How long the test build rests after its keyboard shows.
    pub ready_ms: u64,
    /// One start and end of the test build, in seconds, for the estimate alone.
    pub start_s: u64,
    /// One change of language, in seconds, for the estimate alone.
    pub lang_s: u64,
    /// The cutting and writing after one scene, in seconds, for the estimate alone.
    pub scene_s: u64,
}

/// `[shots.app]`: the test build and its settings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct App {
    /// The gate-only flag that scales it.
    pub scale_flag: String,
    /// The lowest and the highest percent that flag takes.
    pub scales: [u32; 2],
    /// The gate-only flag that leaves its clipboard watch off.
    pub deaf_flag: String,
    /// What its log says once the watch is off.
    pub deaf_line: String,
    /// The gate-only flag before what it hears of the system: that apps are light or dark, as the look is.
    pub system_flag: String,
    /// The gate-only flag before the file of what it hears of other programs, all made up.
    pub posed_flag: String,
    /// What its log says of each pose it took, before the pose's number.
    pub posed_line: String,
    /// That file, in its data folder.
    pub pose: String,
    /// How far the keyboard's shadow reaches past it, in units of its own size.
    pub shade: f64,
    /// Pixels a measured part may be off, where a unit of the app is not more.
    pub off_by: i32,
    /// Pixels that the rehearsal keeps free besides, as the app rounds in its own way.
    pub doubt: i32,
    /// Its settings over the shipped defaults, by section.
    pub settings: toml::Table,
}

/// `[shots.window]`: the test build's Settings window.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    /// The gate-only flag before the width it opens at.
    pub width_flag: String,
    /// Its title, by its text's key.
    pub title: String,
    /// Light or dark as its row has it when new, in a zoom that opens it.
    pub mode: String,
    /// The UI Automation id of the button that closes it.
    pub close: String,
    /// App units between it and the work area's edges.
    pub gap: f64,
    /// The folder of the fonts that the app brings along, from the settings files' folder.
    pub fonts: PathBuf,
}

/// One played scene and the pictures taken from it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// Its name, which its film's file carries.
    pub name: String,
    /// Its zoom.
    pub zoom: String,
    /// Its film is worth keeping.
    #[serde(default)]
    pub film: bool,
    /// What lies on the desk.
    #[serde(default)]
    pub desk: Vec<Placed>,
    /// What the test build hears of other programs meanwhile: an empty text box in front when nothing is said.
    #[serde(default)]
    pub pose: Pose,
    /// The box that is copied.
    #[serde(rename = "box")]
    pub area: Crop,
    /// What Snip takes of it, in a scene that shows its windows.
    #[serde(default)]
    pub snap: Option<Snap>,
    /// What is done, in order.
    pub steps: Vec<Step>,
    /// The book's pictures.
    #[serde(default)]
    pub shot: Vec<Shot>,
    /// Moments for the uncut folder alone.
    #[serde(default)]
    pub still: Vec<Still>,
}

/// One picture of the book, in every language and look.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    /// Its name, which its files start with.
    pub name: String,
    /// What it shows, for the list of the uncut folder.
    pub about: String,
    /// When it is taken.
    pub moment: Moment,
    /// What of the box it holds.
    pub crop: Crop,
    /// Pixels to a page unit.
    pub scale: f64,
    /// The pointer that is laid in.
    #[serde(default)]
    pub pointer: Pointed,
    /// It shows no word, so one picture serves every language and is taken in the run's first one alone.
    #[serde(default)]
    pub once: bool,
    /// The boxes the page asks for, by name.
    pub marks: BTreeMap<String, Spot>,
    /// Those of them that name something else in Arabic.
    #[serde(default)]
    pub rtl: BTreeMap<String, Spot>,
    /// The marks whose things may reach past the picture; what lies in it is marked.
    #[serde(default)]
    pub cuts: BTreeSet<String>,
    /// It shows one end of something wider or higher, so a word may run on past its edges.
    #[serde(default)]
    pub runs_on: bool,
    /// All its edges go over into the page's ground over so many page units, as a shadow in it runs on past them; it keeps
    /// every colour then, since a palette would show that shadow in steps.
    #[serde(default)]
    pub soft: Option<f64>,
}

/// One moment kept uncut alone.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    /// Its name.
    pub name: String,
    /// What it shows.
    pub about: String,
    /// When it is taken.
    pub moment: Moment,
}

impl Shot {
    /// Each mark with its name, as Arabic has it when `rtl`.
    pub fn marks(&self, rtl: bool) -> impl Iterator<Item = (&String, &Spot)> {
        let own = move |name: &String| self.rtl.get(name).filter(|_| rtl);
        let each = self.marks.iter();
        each.map(move |(name, spot)| (name, own(name).unwrap_or(spot)))
    }

    /// What its marks name in any language.
    pub fn all_marks(&self) -> impl Iterator<Item = &Spot> {
        self.marks.values().chain(self.rtl.values())
    }
}

impl Scene {
    /// Every spot of the app that its boxes and marks name, each once, and the badge, which may come into any picture.
    pub fn app_spots(&self) -> BTreeSet<Spot> {
        let crops = self.shot.iter().map(|s| s.crop.spot());
        let marks = self.shot.iter().flat_map(Shot::all_marks);
        // The thing that a mark lies beside says when that mark is on the screen.
        let marks = marks.flat_map(|s| [Some(s), s.beside()]).flatten();
        let all = crops.chain(marks).chain([self.area.spot(), &Spot::Badge]);
        all.filter(|s| s.of_app()).cloned().collect()
    }

    /// Its boxes only count from the keyboard's edge, so no picture of it needs all of that.
    pub fn hangs(&self) -> bool {
        let (board, crops) = (&Spot::Keyboard, self.shot.iter().map(|s| &s.crop));
        let marked = self
            .shot
            .iter()
            .flat_map(Shot::all_marks)
            .any(|s| s == board);
        let mut on = crops.chain([&self.area]).filter(|c| c.spot() == board);
        !marked && on.all(|c| matches!(c, Crop::Page(_)))
    }

    /// All its pictures serve every language, so it is played in one alone and its desk is never mirrored.
    pub fn once(&self) -> bool {
        !self.shot.is_empty() && self.shot.iter().all(|s| s.once)
    }

    /// Where the menu of the tray's icon is asked for, as shares of the room above the keyboard.
    pub fn menu(&self) -> Option<At> {
        self.steps.iter().find_map(|step| match step {
            Step::Tell(Say::Menu(at)) => Some(*at),
            _ => None,
        })
    }

    /// What its steps go to and click or press, in their order.
    pub fn pressed(&self) -> Vec<&Spot> {
        let (mut on, mut all) = (None, Vec::new());
        for step in &self.steps {
            let (to, presses) = match step {
                Step::Go(go) => (Some(&go.to), false),
                Step::Click(go) => (Some(&go.to), true),
                Step::Again(_) | Step::Press => (None, true),
                _ => (None, false),
            };
            on = to.or(on);
            all.extend(on.filter(|_| presses));
        }
        all
    }

    /// It presses a button in a row of Settings, or picks or ticks something there, so the test build is not as it was until
    /// its steps are done.
    pub fn changes(&self) -> bool {
        let mut pressed = self.pressed().into_iter();
        pressed.any(|to| {
            let row = matches!(to, Spot::Button(_) | Spot::Buttons(_) | Spot::Between(_));
            row || matches!(to, Spot::Choice(_) | Spot::Tile(_))
        })
    }

    /// The keys it turns on or off, or clicks.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().filter_map(|s| match s {
            Step::Key(turn) => Some(turn.id.as_str()),
            Step::Click(Go {
                to: Spot::Id(id), ..
            }) => Some(id),
            _ => None,
        })
    }
}

impl Shots {
    /// The zoom that `scene` names.
    pub fn zoom_of(&self, scene: &Scene) -> Option<&Zoom> {
        self.zoom.iter().find(|z| z.name == scene.zoom)
    }

    /// Every key that a scene of `zoom` turns on or off, each once, so all are off before the next scene.
    pub fn turned(&self, zoom: &Zoom) -> BTreeSet<&str> {
        let scenes = self.scene.iter().filter(|s| s.zoom == zoom.name);
        let ids = scenes.flat_map(|s| &s.steps).filter_map(|s| match s {
            Step::Key(turn) => Some(turn.id.as_str()),
            _ => None,
        });
        ids.collect()
    }

    /// The names of the book's pictures, in the table's order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let shots = self.scene.iter().flat_map(|s| &s.shot);
        shots.map(|s| s.name.as_str())
    }
}

#[cfg(test)]
pub(super) mod tests;
