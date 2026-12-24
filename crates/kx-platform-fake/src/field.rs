//! A fake field watch: the test scripts the focused box and what it holds, and the fake counts every read.

use crate::lock;
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldChange, FieldConfig, FieldError, FieldKind, FieldRun, FieldWatch};
use run::FakeRun;
use std::fmt;
use std::sync::{Arc, Mutex};

/// The callback a watch tells on each focus change.
type Tell = Box<dyn Fn(FieldChange) + Send>;

/// The callback a watch tells on each move of the caret, once it asked.
type Moved = Box<dyn Fn() + Send>;

/// What the watch did, and what the test set for it.
struct Log {
    kind: FieldKind,
    box_id: u64,
    /// The kind of a box focus moved to unheard, which reads see until the next told move.
    unheard: Option<FieldKind>,
    /// The system named no box at the last look.
    missed: bool,
    before: Option<String>,
    /// The text selected right after `before`; empty for a caret.
    selected: String,
    ends: Option<bool>,
    /// Fails every read until focus moves to a new box.
    read_fail: Option<FieldError>,
    watch_fail: Option<FieldError>,
    config: Option<FieldConfig>,
    before_calls: usize,
    ends_calls: usize,
    looks: usize,
    nudges: usize,
    /// The text the latest `ends_with` asked about.
    last_ends: Option<Redacted<String>>,
    watches: usize,
    stops: usize,
}

impl Default for Log {
    fn default() -> Self {
        Self {
            kind: FieldKind::None,
            box_id: 0,
            unheard: None,
            missed: false,
            before: None,
            selected: String::new(),
            ends: None,
            read_fail: None,
            watch_fail: None,
            config: None,
            before_calls: 0,
            ends_calls: 0,
            looks: 0,
            nudges: 0,
            last_ends: None,
            watches: 0,
            stops: 0,
        }
    }
}

impl Log {
    /// Whether a read may reach the box: only a box told as a text box is asked, as on the real adapter.
    fn readable(&self) -> bool {
        self.kind.reads()
    }

    /// The kind a read finds: the box focus moved to unheard, else the one told.
    fn seen(&self) -> FieldKind {
        self.unheard.unwrap_or(self.kind)
    }
}

/// The log, and each live watch's callbacks by its number, kept apart so `focus` tells with the log unlocked.
#[derive(Default)]
struct Shared {
    tells: Mutex<Vec<(usize, Tell)>>,
    moves: Mutex<Vec<(usize, Moved)>>,
    log: Mutex<Log>,
}

/// A field watch shared by its clones: focus starts on no box, and only a text box is read, the scripted text cut to the
/// read cap and the asked words.
///
/// The scripted text, selection and `ends_with` answer stay across focus changes; a read failure lasts only for its
/// box. A `tell` runs under the fake's lock, so it must not call `focus` or drop its run. Each live watch hears every
/// change, as the real adapter runs one watch per module.
#[derive(Clone, Default)]
pub struct FakeFieldWatch {
    shared: Arc<Shared>,
}

impl FakeFieldWatch {
    /// A watch with focus on no box and nothing scripted.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves focus to a new box of `kind`, with a fresh `box_id`, and tells each live watch at once on this thread.
    pub fn focus(&self, kind: FieldKind) {
        lock(&self.shared.log).box_id += 1;
        self.turn(kind);
    }

    /// Turns the box with focus into one of `kind`, as an editor's once its file is loaded, and tells each live watch the
    /// same `box_id` at once on this thread.
    pub fn turn(&self, kind: FieldKind) {
        let change = {
            let mut log = lock(&self.shared.log);
            log.kind = kind;
            log.unheard = None;
            log.missed = false;
            log.read_fail = None;
            FieldChange {
                kind,
                box_id: log.box_id,
            }
        };
        self.tell(change);
    }

    /// Makes the system name no box, as when it answers too late: each live watch is told so at once on this thread, but
    /// a password box stays one. Looks still find the box, and `find` or a watch's `nudge` tells it again.
    pub fn miss(&self) {
        {
            let mut log = lock(&self.shared.log);
            if log.kind == FieldKind::Password {
                return;
            }
            log.unheard = Some(log.seen());
            log.kind = FieldKind::Unknown;
            log.missed = true;
        }
        self.tell(FieldChange::UNSEEN);
    }

    /// The watch looks again by itself after a `miss`, and tells the box with focus; nothing without a miss.
    pub fn find(&self) {
        let found = {
            let log = lock(&self.shared.log);
            log.missed.then(|| log.seen())
        };
        if let Some(kind) = found {
            self.turn(kind);
        }
    }

    /// Tells each live watch `change`.
    fn tell(&self, change: FieldChange) {
        for (_, tell) in lock(&self.shared.tells).iter() {
            tell(change);
        }
    }

    /// Moves the caret in the box with focus, and tells each live watch that asked at once on this thread.
    pub fn move_caret(&self) {
        for (_, moved) in lock(&self.shared.moves).iter() {
            moved();
        }
    }

    /// Moves focus to a box of `kind` that raises no focus event: `kind` and the module keep the box told last, and
    /// reads and looks find the new one under the same id, as the real adapter checks the kind afresh at each read.
    pub fn move_unheard(&self, kind: FieldKind) {
        lock(&self.shared.log).unheard = Some(kind);
    }

    /// Makes a text box hold `text` before its cursor, or before its selection's start, or not tell with `None`.
    pub fn set_before(&self, text: Option<&str>) {
        lock(&self.shared.log).before = text.map(str::to_owned);
    }

    /// Selects `text` right after the text before the cursor; empty leaves a caret. Reads still end before it.
    pub fn select(&self, text: &str) {
        text.clone_into(&mut lock(&self.shared.log).selected);
    }

    /// Makes `ends_with` in a text box answer `ends`, whatever text it asks about, while it holds no selection.
    pub fn set_ends(&self, ends: Option<bool>) {
        lock(&self.shared.log).ends = ends;
    }

    /// Refuses the next watch with `error`; a debug build stops on one `FieldWatch::watch` never returns.
    pub fn fail_watch(&self, error: FieldError) {
        let ported = matches!(error, FieldError::Unavailable | FieldError::Refused);
        debug_assert!(ported, "the port never returns {error:?} from a watch");
        lock(&self.shared.log).watch_fail = Some(error);
    }

    /// Fails every read of the focused box with `error`, `ends_with` answering `None`, until focus moves.
    pub fn fail_reads(&self, error: FieldError) {
        lock(&self.shared.log).read_fail = Some(error);
    }

    /// Lets reads of the focused box through again, as an app does once it is no longer busy.
    pub fn heal_reads(&self) {
        lock(&self.shared.log).read_fail = None;
    }

    /// The focused box's id; 0 before any focus.
    #[must_use]
    pub fn box_id(&self) -> u64 {
        lock(&self.shared.log).box_id
    }

    /// Whether a watch is held, from its start until the module drops it.
    #[must_use]
    pub fn watching(&self) -> bool {
        let log = lock(&self.shared.log);
        log.watches > log.stops
    }

    /// How many watches started.
    #[must_use]
    pub fn watches(&self) -> usize {
        lock(&self.shared.log).watches
    }

    /// The config the latest watch took, kept after it stops.
    #[must_use]
    pub fn config(&self) -> Option<FieldConfig> {
        lock(&self.shared.log).config
    }

    /// How many `before_cursor` calls the runs took, unread and failed ones too.
    #[must_use]
    pub fn before_calls(&self) -> usize {
        lock(&self.shared.log).before_calls
    }

    /// How many `ends_with` calls the runs took, unread ones too.
    #[must_use]
    pub fn ends_calls(&self) -> usize {
        lock(&self.shared.log).ends_calls
    }

    /// How many `look` calls the runs took, failed ones too.
    #[must_use]
    pub fn looks(&self) -> usize {
        lock(&self.shared.log).looks
    }

    /// How many `nudge` calls the runs took, in a named box too.
    #[must_use]
    pub fn nudges(&self) -> usize {
        lock(&self.shared.log).nudges
    }

    /// The text the latest `ends_with` asked about, unread ones too; `None` before any.
    #[must_use]
    pub fn last_ends(&self) -> Option<Redacted<String>> {
        lock(&self.shared.log).last_ends.clone()
    }
}

impl fmt::Debug for FakeFieldWatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let log = lock(&self.shared.log);
        f.debug_struct("FakeFieldWatch")
            .field("kind", &log.kind)
            .field("box_id", &log.box_id)
            .field("watching", &(log.watches > log.stops))
            .finish_non_exhaustive()
    }
}

impl FieldWatch for FakeFieldWatch {
    fn watch(&self, cfg: FieldConfig, tell: Tell) -> Result<Box<dyn FieldRun>, FieldError> {
        let mut log = lock(&self.shared.log);
        if let Some(error) = log.watch_fail.take() {
            return Err(error);
        }
        log.config = Some(cfg);
        log.watches += 1;
        let id = log.watches;
        drop(log);
        lock(&self.shared.tells).push((id, tell));
        let shared = Arc::clone(&self.shared);
        Ok(Box::new(FakeRun { shared, cfg, id }))
    }
}

mod run;

#[cfg(test)]
mod tests;
