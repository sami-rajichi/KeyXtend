//! The rehearsal's stage with what the tests of the steps ask of it: every act in words, a run that must end, and a badge
//! that nothing names.

use super::super::*;
use crate::shots::rehearse::stage::Dry;
pub use crate::shots::rehearse::stage::START;
use crate::shots::rig::{Rig, tests::rig};
use crate::shots::table::tests::shipped;

/// How long the hold lasts on it, in µs.
pub const HOLD: i64 = 1_500_000;

/// The stage.
pub struct Fake {
    /// The rehearsal's.
    pub dry: Dry<'static>,
    /// Each act.
    pub said: Vec<String>,
    /// The check fails at this act.
    pub ends: Option<usize>,
    /// Nothing says where the badge is, though it shows.
    pub mute: bool,
}

impl Fake {
    /// The stage of the shipped scene with a menu, in language `lang`.
    pub fn new(lang: &str) -> Self {
        let (scene, lang) = (hold(), lang.to_string());
        Self::of(&scene, &lang).0
    }

    /// The stage of `scene` in language `lang`, whether its desk is mirrored, and its rig.
    pub fn of(scene: &Scene, lang: &str) -> (Self, bool, &'static Rig<'static>) {
        let rig = rig(&scene.zoom);
        let lang = rig.set.table.lang.iter().find(|l| l.name == lang);
        let zoom = rig.set.table.zoom_of(scene).expect("its zoom");
        let dress = zoom.dress(&rig.set.table.look[0]);
        let look = rig.set.themes.find(dress.0);
        let look = &look.expect("a theme").look;
        let made = Dry::new(rig, scene, lang.expect("a language"), (look, dress));
        let (dry, rtl) = made.expect("a stage");
        let fake = Self {
            dry,
            said: Vec::new(),
            ends: None,
            mute: false,
        };
        (fake, rtl, rig)
    }

    fn say(&mut self, what: String) {
        self.said.push(what);
    }
}

impl Stage for Fake {
    fn now_us(&self) -> i64 {
        self.dry.now_us()
    }

    fn check(&self) -> Result<(), String> {
        if self.ends.is_some_and(|n| self.said.len() >= n) {
            return Err("the owner took the mouse".into());
        }
        Ok(())
    }

    fn find(&self, spot: &Spot) -> Result<Option<Rect>, String> {
        let hidden = self.mute && *spot == Spot::Badge;
        self.dry.find(spot).map(|r| r.filter(|_| !hidden))
    }

    fn guess(&self, spot: &Spot) -> Option<Rect> {
        self.dry.badge().filter(|_| *spot == Spot::Badge)
    }

    fn turn(&mut self, turn: &Turn) -> Result<(), String> {
        self.say(format!("{} {}", turn.id, turn.on));
        self.dry.turn(turn)
    }

    fn go(&mut self, to: Point) -> Result<(), String> {
        self.say(format!("go {} {}", to.x, to.y));
        self.dry.go(to)
    }

    fn click(&mut self) -> Result<(), String> {
        self.say("click".into());
        self.dry.click()
    }

    fn again(&mut self) -> Result<(), String> {
        self.say("again".into());
        self.dry.again()
    }

    fn press(&mut self) -> Result<i64, String> {
        self.say("press".into());
        self.dry.press()
    }

    fn release(&mut self) -> Result<(), String> {
        self.say("release".into());
        self.dry.release()
    }

    fn until(&mut self, what: &Until) -> Result<(), String> {
        self.say(format!("{what:?}"));
        self.dry.until(what)
    }

    fn tell(&mut self, say: &Say) -> Result<(), String> {
        self.say(format!("tell {say:?}"));
        self.dry.tell(say)
    }

    fn still(&mut self) -> Result<(), String> {
        self.say("still".into());
        self.dry.still()
    }

    fn opened_us(&self) -> Option<i64> {
        self.dry.opened_us()
    }

    fn windows(&self) -> Vec<Rect> {
        self.dry.windows()
    }

    fn words(&self) -> Vec<Rect> {
        self.dry.words()
    }

    fn view(&self) -> Option<&'static View> {
        self.dry.view()
    }

    fn shape(&self) -> Option<Shape> {
        self.dry.shape()
    }

    fn scale(&self) -> f64 {
        self.dry.scale()
    }
}

/// The shipped scene `name`.
pub fn scene(name: &str) -> Scene {
    let found = shipped().scene.into_iter().find(|s| s.name == name);
    found.expect("the scene")
}

/// The shipped scene that holds a file until its menu opens.
pub fn hold() -> Scene {
    scene("menu")
}
