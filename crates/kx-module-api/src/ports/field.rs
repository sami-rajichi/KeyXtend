//! The focused box (ADR-0033): its kind on each focus change, and at most a few words before its cursor, which only
//! `ReadFocusedText` reaches. Every text read stays in `Redacted`.

use crate::{Capability, Redacted, ServiceId, ServiceKey};
use thiserror::Error;

/// What kind of box has focus.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FieldKind {
    /// A box for plain text.
    Text,
    /// A password box.
    Password,
    /// A box whose kind the app does not tell.
    Unknown,
    /// No box has focus.
    None,
}

impl FieldKind {
    /// True when a box of this kind may be read: only a text box is, on every platform.
    #[must_use]
    pub fn reads(self) -> bool {
        self == Self::Text
    }
}

/// Told on each focus change; a new `box_id` means a new box.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FieldChange {
    /// The kind of the box with focus now.
    pub kind: FieldKind,
    /// Names the box, so a module notices a new one.
    pub box_id: u64,
}

impl FieldChange {
    /// What is told while the system names no box: one of unknown kind and with no id.
    pub const UNSEEN: Self = Self {
        kind: FieldKind::Unknown,
        box_id: 0,
    };
}

/// How the platform reads the box; the module fills it from its settings.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FieldConfig {
    /// The longest one read may take, in ms.
    pub read_ms: u32,
    /// The longest text one read takes before the cursor, in characters; a longer one is cut to whole words.
    pub read_chars: u16,
}

impl FieldConfig {
    /// True when `text` holds at most `read_chars` characters, so one read can check that the box ends with it.
    #[must_use]
    pub fn fits(&self, text: &str) -> bool {
        text.chars().count() <= usize::from(self.read_chars)
    }
}

/// What one read of the focused box found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldRead {
    /// The kind of the box the platform saw at the read, or told last when nothing was read.
    pub kind: FieldKind,
    /// At most the asked words before the cursor, or before a selection's start; `None` when the app does not tell,
    /// or the box is no text box.
    pub text: Option<Redacted<String>>,
}

/// What one check of the focused box's end found.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FieldEnds {
    /// The kind of the box the platform saw at the check, or told last when nothing was checked.
    pub kind: FieldKind,
    /// Whether the text before the cursor ends with the asked text, false too for a box that is no text box or holds
    /// a selection; `None` when it cannot tell, as after a timeout, with no caret, or with its selection unknown.
    pub ends: Option<bool>,
    /// True when a selection that holds text gave the no, so a pick would type over it.
    pub selected: bool,
}

impl FieldEnds {
    /// What a check of a box of `kind` that holds no selection found.
    #[must_use]
    pub const fn new(kind: FieldKind, ends: Option<bool>) -> Self {
        Self {
            kind,
            ends,
            selected: false,
        }
    }

    /// The no of a box of `kind` whose selection holds text.
    #[must_use]
    pub const fn selection(kind: FieldKind) -> Self {
        Self {
            kind,
            ends: Some(false),
            selected: true,
        }
    }
}

/// Why the box could not be watched or read.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum FieldError {
    /// The platform cannot watch or read boxes.
    #[error("the system cannot read the focused box")]
    Unavailable,
    /// A read took longer than `FieldConfig::read_ms`.
    #[error("reading the focused box took too long")]
    TimedOut,
    /// The OS or the app refused.
    #[error("the app refused to tell what its box holds")]
    Refused,
}

/// A running watch on the platform's side. Dropping it stops the watch.
pub trait FieldRun: Send {
    /// The kind of the box with focus now.
    fn kind(&self) -> FieldKind;

    /// At most `max_words` words before the cursor, or before a selection's start, read within `FieldConfig::read_ms`,
    /// with the kind of box the read saw; no text when the app does not tell, or the box is a password or unknown box.
    ///
    /// # Errors
    /// `TimedOut` when the read takes too long, `Refused` when the app refuses, `Unavailable` when nothing can read.
    fn before_cursor(&mut self, max_words: u8) -> Result<FieldRead, FieldError>;

    /// Whether the text just before the cursor ends with `text`, with the kind of box the check saw; a selection that
    /// is not empty, which the answer names, or a box that is no text box, never ends with it.
    fn ends_with(&mut self, text: &Redacted<String>) -> FieldEnds;

    /// The box with focus now, looked at afresh within `FieldConfig::read_ms`, for a focus change the OS told late or
    /// never; it reads no text and keeps nothing. `None` when focus is in our own process.
    ///
    /// # Errors
    /// `TimedOut` when the look takes too long, `Refused` when the OS refuses, `Unavailable` when nothing can look.
    fn look(&mut self) -> Result<Option<FieldChange>, FieldError>;

    /// The user typed or clicked: when the system named no box and no look is coming, the watch looks once more by itself
    /// and tells what it finds. A named box is asked nothing, and this never waits.
    fn nudge(&mut self) {}

    /// From now on also tells `moved` each move of the caret in the box with focus, our own keys' echoes too, on any
    /// thread and with no text. It tells none where presses elsewhere are told instead.
    fn hear_caret(&mut self, moved: Box<dyn Fn() + Send>) {
        drop(moved);
    }
}

/// Watches the focused box in other apps; the platform provides it.
pub trait FieldWatch: Send + Sync {
    /// Starts a watch as `cfg` says; `tell` hears each focus change, on any thread. It runs under the run's lock, so a
    /// caller must not drop the run while holding a lock that its `tell` also takes.
    ///
    /// # Errors
    /// `Unavailable` when the platform cannot watch, `Refused` when the OS refuses.
    fn watch(
        &self,
        cfg: FieldConfig,
        tell: Box<dyn Fn(FieldChange) + Send>,
    ) -> Result<Box<dyn FieldRun>, FieldError>;
}

/// The end of `text` from the start of its last `max` words, with what follows them; empty when it keeps none.
/// Every field watch cuts with it, so the fake and the platforms agree.
#[must_use]
pub fn last_words(text: &str, max: u8) -> &str {
    let mut starts = Vec::new();
    let mut gap = true;
    for (at, c) in text.char_indices() {
        if gap && !c.is_whitespace() {
            starts.push(at);
        }
        gap = c.is_whitespace();
    }
    let skip = starts.len().saturating_sub(usize::from(max));
    let from = starts.get(skip).copied().unwrap_or(text.len());
    &text[from..]
}

/// `text` after its first word, which a cut at the read cap may have split; empty when it holds one word.
#[must_use]
pub fn after_first(text: &str) -> &str {
    text.find(char::is_whitespace).map_or("", |at| &text[at..])
}

/// The end of `text` one read of at most `chars` characters takes: all of it when it fits, else its last `chars`
/// characters without the first word they may split.
#[must_use]
pub fn read_end(text: &str, chars: usize) -> &str {
    let skip = text.chars().count().saturating_sub(chars);
    if skip == 0 {
        return text;
    }
    let at = text
        .char_indices()
        .nth(skip)
        .map_or(text.len(), |(at, _)| at);
    after_first(&text[at..])
}

/// The field watch service; it needs `ReadFocusedText`.
pub struct FieldWatchKey;

impl ServiceKey for FieldWatchKey {
    type Api = dyn FieldWatch;
    const ID: ServiceId = ServiceId::new("field-watch");
    const CAPABILITY: Option<Capability> = Some(Capability::ReadFocusedText);
}

#[cfg(test)]
mod tests;
