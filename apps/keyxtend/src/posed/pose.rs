//! What the picture tool tells the gate build that is filmed: a small file with the box in front, what the scroll pad
//! finds, the marked text, what the app's own lists hold and the addresses known from before, all made up. It is read
//! again while the app runs, so each scene begins as it needs to.

use super::beside::Beside;
use super::made::Made;
#[cfg(feature = "mod-snip")]
use super::snip::{self, Snip};
use super::strip::Marked;
use super::typed::{self, Line};
#[cfg(feature = "mod-voice")]
use super::voice::{self, Voice};
use kx_module_api::ports::Rect;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use std::{fs, io, thread};
use toml::{Table, Value};

/// What the log says of each pose the app took, before its number; the tool goes on only with it.
pub const LINE: &str = "posed for a picture, a gate build, never for daily use: ";
/// How often the file is read again.
const EVERY: Duration = Duration::from_millis(50);
/// The reading thread's name, as a debugger shows it.
const THREAD: &str = "gate-pose";

/// What the scroll pad finds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    /// Nothing it could scroll.
    #[default]
    None,
    /// A page whose place nobody tells, so no frame shows.
    Unseen,
    /// A page in this box on the screen, which the frame goes around.
    At(Rect),
}

/// One pose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pose {
    /// Its number: another one is another pose.
    pub number: u64,
    /// The number of the box in front, which a pose keeps that only types or clicks.
    pub boxed: u64,
    /// The box in front takes a password.
    pub secret: bool,
    /// The text before the cursor of the box in front.
    pub before: String,
    /// What the scroll pad finds.
    pub page: Page,
    /// The addresses known from before; only the first pose's count.
    pub emails: Vec<String>,
    /// The version that this copy tells; only the first pose's counts.
    pub version: Option<String>,
    /// How far its keyboard hangs past the work area's right and lower edge, in pixels; only the first pose's counts.
    pub past: [i32; 2],
    /// The marked text or the caret in the box in front.
    pub marked: Marked,
    /// What the app's own lists hold.
    pub made: Made,
    /// What comes up beside the keyboard.
    pub beside: Beside,
    /// What is typed as it comes, and into which line: each text of a form into the next of its lines.
    pub typed: Option<(Line, Vec<String>)>,
    /// What the dictation bar or the Voice panel shows.
    #[cfg(feature = "mod-voice")]
    pub voice: Option<Voice>,
    /// What Snip's windows show.
    #[cfg(feature = "mod-snip")]
    pub snip: Option<Snip>,
}

/// The box `[x, y, width, height]` in physical pixels; an empty list is a page nobody tells the place of.
fn page(value: &Value) -> Option<Page> {
    match *sides(value)?.as_slice() {
        [] => Some(Page::Unseen),
        [x, y, w, h] => Some(Page::At(Rect { x, y, w, h })),
        _ => None,
    }
}

/// The whole numbers in `value`.
pub(super) fn sides(value: &Value) -> Option<Vec<i32>> {
    let each = value.as_array()?.iter();
    each.map(|v| v.as_integer()?.try_into().ok()).collect()
}

/// The texts in `value`.
pub(super) fn texts(value: &Value) -> Option<Vec<String>> {
    let each = value.as_array()?.iter();
    each.map(|v| v.as_str().map(str::to_owned)).collect()
}

impl Pose {
    /// The pose that `text` tells; none when it holds anything else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut pose = Self::default();
        for (key, value) in &text.parse::<Table>().ok()? {
            match key.as_str() {
                "number" => pose.number = value.as_integer()?.try_into().ok()?,
                "secret" => pose.secret = value.as_bool()?,
                "before" => value.as_str()?.clone_into(&mut pose.before),
                "page" => pose.page = page(value)?,
                "emails" => pose.emails = texts(value)?,
                "version" => pose.version = Some(value.as_str()?.into()),
                "past" => pose.past = sides(value)?.try_into().ok()?,
                "typed" => pose.typed = Some(typed::read(value)?),
                #[cfg(feature = "mod-voice")]
                "voice" => pose.voice = Some(voice::read(value)?),
                #[cfg(not(feature = "mod-voice"))]
                "voice" => {}
                #[cfg(feature = "mod-snip")]
                "snip" => pose.snip = Some(snip::read(value)?),
                #[cfg(not(feature = "mod-snip"))]
                "snip" => {}
                key => {
                    let marked = pose.marked.take(key, value);
                    let made = marked.or_else(|| pose.made.take(key, value));
                    made.or_else(|| pose.beside.take(key, value))?;
                }
            }
        }
        pose.boxed = pose.number;
        Some(pose)
    }

    /// It only types or clicks in the box that is in front already.
    fn goes_on(&self) -> bool {
        self.typed.is_some() || self.marked.copied
    }
}

/// Hears each new pose.
type Ear = Box<dyn Fn(&Pose) + Send>;

/// The poses of one file: the one now, and who hears the next.
pub struct Poses {
    file: PathBuf,
    now: Mutex<Pose>,
    ears: Mutex<Vec<Ear>>,
}

/// What `m` holds, also after a panic elsewhere.
pub(super) fn held<T: ?Sized>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Poses {
    /// The poses of `file`, read once; without one it is an empty text box and no page.
    #[must_use]
    pub fn open(file: PathBuf) -> Arc<Self> {
        let poses = Self {
            file,
            now: Mutex::default(),
            ears: Mutex::default(),
        };
        poses.look();
        Arc::new(poses)
    }

    /// Reads the file again and again on a thread of its own, for as long as somebody keeps `self`.
    ///
    /// # Errors
    /// When the thread does not start.
    pub fn follow(self: &Arc<Self>) -> io::Result<()> {
        let poses = Arc::downgrade(self);
        let read = move || {
            while let Some(poses) = poses.upgrade() {
                poses.look();
                drop(poses);
                thread::sleep(EVERY);
            }
        };
        let thread = thread::Builder::new().name(THREAD.into());
        thread.spawn(read).map(drop)
    }

    /// Reads the file and takes a pose of another number: each ear hears it, then the log says so.
    pub fn look(&self) {
        let text = fs::read_to_string(&self.file).ok();
        let Some(mut pose) = text.as_deref().and_then(Pose::parse) else {
            return;
        };
        let (number, last) = (pose.number, self.now());
        if number == last.number {
            return;
        }
        if pose.goes_on() {
            pose.boxed = last.boxed;
        }
        *held(&self.now) = pose.clone();
        for ear in &*held(&self.ears) {
            ear(&pose);
        }
        tracing::warn!("{LINE}{number}");
    }

    /// The pose now.
    #[must_use]
    pub fn now(&self) -> Pose {
        held(&self.now).clone()
    }

    /// The folder of the file, in which the picture tool lays what a pose names.
    #[must_use]
    pub fn folder(&self) -> PathBuf {
        self.file.parent().map_or_default(Path::to_owned)
    }

    /// Has `ear` hear each new pose.
    pub fn hear(&self, ear: Ear) {
        held(&self.ears).push(ear);
    }
}

#[cfg(test)]
pub(super) mod tests;
