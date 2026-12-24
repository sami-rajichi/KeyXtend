//! What a scene does, step by step, and the moments its pictures are taken at.

use serde::Deserialize;

use super::{At, Spot};

/// A key to turn on or off.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    /// Its board id.
    pub id: String,
    /// On or off.
    pub on: bool,
    /// Where on it the click lands.
    pub at: At,
}

/// A place to go to.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Go {
    /// The thing.
    pub to: Spot,
    /// Where on it, as shares of its width and height; on a text it counts from its own start.
    pub at: At,
    /// How far from there, in app units to the right and down; on the desk Arabic goes as far to the left, while the app's
    /// own parts keep their sides.
    #[serde(default)]
    pub by: At,
    /// Both for Arabic, taken as they stand.
    pub rtl: Option<Land>,
}

/// Where a way ends in Arabic, as `Go` has it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Land {
    /// Where on the thing.
    pub at: At,
    /// How far from there.
    #[serde(default)]
    pub by: At,
}

impl Go {
    /// Where on its thing it ends and how far from there; `rtl` for Arabic.
    pub fn land(&self, rtl: bool) -> Land {
        let (at, by) = (self.at, self.by);
        match self.rtl {
            Some(own) if rtl => own,
            None if rtl && self.to.on_desk() => Land {
                at: self.to.turned(at),
                by: [-by[0], by[1]],
            },
            _ => Land { at, by },
        }
    }
}

/// What a step waits for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Until {
    /// The desk's menu is open.
    Menu,
    /// A thing on the desk is held.
    Held,
    /// Nothing on the desk is held any more.
    Dropped,
    /// A part or a window of the test build shows.
    Shows(Spot),
    /// The scroll pad's frame shows around the page it finds.
    Framed,
    /// The test build shows all that this view of `shown` holds, each chip and tile with its words.
    View(String),
}

/// A line of the test build that takes letters, as its own part of the poses names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Into {
    /// The box in front, for the words over the keys.
    Box,
    /// The search of the clipboard history.
    Clip,
    /// The line of Quick-fill's page that waits.
    Fill,
    /// The line of the page of Settings that shows.
    Settings,
}

impl Into {
    /// The name that the test build knows it by.
    pub fn name(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Clip => "clip",
            Self::Fill => "fill",
            Self::Settings => "settings",
        }
    }
}

/// A notice of the test build's own, as `apps/keyxtend/src/posed/beside.rs` knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Note {
    /// The question whether to look for new versions.
    News,
    /// What a copy lacks that was installed the simple way.
    Simple,
    /// The scroll pad stopped after an error.
    Stopped,
}

impl Note {
    /// The name that the test build knows it by.
    pub fn name(self) -> &'static str {
        match self {
            Self::News => "news",
            Self::Simple => "simple",
            Self::Stopped => "stopped",
        }
    }
}

/// What the test build is told while a scene runs.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Say {
    /// The strip's Copy shows as right after a click, without one.
    Copied,
    /// The banner shows this notice.
    Note(Note),
    /// The menu of the tray's icon opens in the scene's language, as after a click at these shares of the room above the
    /// keyboard.
    Menu(At),
    /// The dictation bar or the Voice panel shows this page (`apps/keyxtend/src/posed/voice/sheets.rs`).
    Voice(String),
    /// Snip's windows show this page over the scene's own ground (`apps/keyxtend/src/posed/snip/sheets.rs`).
    Snip(String),
    /// What it was told to open goes.
    Away,
    /// The first login of the scene's lists comes into the lines of Quick-fill's form, from its name downwards.
    Login,
    /// The text of this name in the language comes into this line, as the keyboard's own keys send theirs.
    #[serde(untagged)]
    Typed {
        /// The line.
        into: Into,
        /// The text's name.
        word: String,
    },
}

/// One step of a scene.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Step {
    /// Turns a key on or off with a click, unless it is so already.
    Key(Turn),
    /// Moves the pointer.
    Go(Go),
    /// Moves the pointer and clicks.
    Click(Go),
    /// Clicks so many times more where the pointer is, slowly enough to see each.
    Again(u32),
    /// Presses the left button where the pointer is.
    Press,
    /// Lets it go.
    Release,
    /// Waits for something to happen.
    Until(Until),
    /// Tells the test build something, and waits until it took it.
    Tell(Say),
    /// Waits until nothing in the box moves.
    Still,
    /// Names the picture on the screen now.
    Mark(String),
    /// The kept film starts here.
    Film,
}

/// When a picture is taken.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Moment {
    /// As the scene ends.
    End,
    /// Where a `mark` step named it.
    Mark(String),
    /// This share of the ring's own time after the press.
    Hold(f64),
    /// This share of the burst's time after the hold fired.
    Burst(f64),
}

impl Moment {
    /// Something moves then, so the copies around it must lie close together.
    pub fn moving(&self) -> bool {
        matches!(self, Self::Hold(_) | Self::Burst(_))
    }
}
