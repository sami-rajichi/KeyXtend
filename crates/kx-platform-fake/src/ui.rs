//! Fakes of the UI ports: screens, the window guard and backdrops.

mod scaled;

use crate::lock;
use kx_module_api::ports::{Point, Rect, Screen};
use kx_platform::ui::{
    Backdrop, BackdropKind, FocusToken, OnScale, Screens, UiError, Watched, WindowGuard,
};
use scaled::Scaled;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

/// Screens with work areas and a pointer the test sets.
#[derive(Debug, Default)]
pub struct FakeScreens {
    areas: Mutex<Vec<Screen>>,
    cursor: Mutex<Point>,
    cursor_error: Mutex<Option<UiError>>,
}

impl FakeScreens {
    /// Screens with `areas` and the pointer at `cursor`.
    #[must_use]
    pub fn new(areas: Vec<Screen>, cursor: Point) -> Self {
        Self {
            areas: Mutex::new(areas),
            cursor: Mutex::new(cursor),
            cursor_error: Mutex::default(),
        }
    }

    /// Replaces the screens, as when one is plugged in or out.
    pub fn set_areas(&self, areas: Vec<Screen>) {
        *lock(&self.areas) = areas;
    }

    /// Moves the pointer.
    pub fn set_cursor(&self, at: Point) {
        *lock(&self.cursor) = at;
    }

    /// Makes `cursor` fail with `error`, or answer again with `None`.
    pub fn set_cursor_error(&self, error: Option<UiError>) {
        *lock(&self.cursor_error) = error;
    }
}

impl Screens for FakeScreens {
    fn work_areas(&self) -> Vec<Screen> {
        lock(&self.areas).clone()
    }

    fn cursor(&self) -> Result<Point, UiError> {
        match *lock(&self.cursor_error) {
            Some(error) => Err(error),
            None => Ok(*lock(&self.cursor)),
        }
    }
}

/// One call the fake window guard took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardCall {
    /// `guard_own(spare, top)`.
    GuardOwn(Vec<String>, Option<String>),
    /// `shape(title, rects)`.
    Shape(String, Vec<Rect>),
    /// `lift_alone(title)`.
    LiftAlone(String),
    /// `watch_entries(title)`.
    WatchEntries(String),
    /// `unwatch_entries(title)`.
    UnwatchEntries(String),
    /// `lay_under(title, under)`.
    LayUnder(String, String),
    /// `lay_low(title)`.
    LayLow(String),
    /// `mark_pages(title)`.
    MarkPages(String),
    /// `shield(title, on)`.
    Shield(String, bool),
    /// `last_front`, with its answer.
    LastFront(Option<FocusToken>),
    /// `give_back(keep)`, with the last front window it gave the focus to then.
    GiveBack(Option<String>, Option<FocusToken>),
    /// `cap_lifts(max, window)`.
    CapLifts(u32, Duration),
}

/// A window guard that records every call, refused or not; `guard_own` reports the count the test chose.
#[derive(Debug, Default)]
pub struct FakeWindowGuard {
    count: AtomicUsize,
    unguarded: AtomicBool,
    error: Mutex<Option<UiError>>,
    /// The error `shield` alone gives, after `error`.
    shield_error: Mutex<Option<UiError>>,
    /// The titles `shield` fails on, each with its error, before `shield_error`.
    failing: Mutex<Vec<(String, UiError)>>,
    /// The titles shielded now, the latest last.
    shields: Mutex<Vec<String>>,
    calls: Mutex<Vec<GuardCall>>,
    /// What `last_front` answers.
    front: Mutex<Option<FocusToken>>,
    /// Who hears a new scale.
    scaled: Scaled,
}

impl FakeWindowGuard {
    /// A guard whose `guard_own` says it guards `count` windows.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self {
            count: AtomicUsize::new(count),
            ..Self::default()
        }
    }

    /// The system takes a new scale that running programs are not told of; false when nobody hears it.
    pub fn rescale(&self) -> bool {
        self.scaled.tell()
    }

    /// Makes later `last_front` calls answer `front`, as when the user moves to another app or it closes.
    pub fn set_last_front(&self, front: Option<FocusToken>) {
        *lock(&self.front) = front;
    }

    /// Sets how many windows later `guard_own` calls report.
    pub fn set_count(&self, count: usize) {
        self.count.store(count, Ordering::SeqCst);
    }

    /// Makes later `watch_entries` calls find the window shown but not guarded yet while `unguarded`.
    pub fn set_unguarded(&self, unguarded: bool) {
        self.unguarded.store(unguarded, Ordering::SeqCst);
    }

    /// Refuses later `guard_own`, `shape`, `lift_alone`, `watch_entries`, `lay_under`, `lay_low`, `mark_pages` and
    /// `shield` calls with `error`, or takes them again with `None`.
    pub fn set_error(&self, error: Option<UiError>) {
        *lock(&self.error) = error;
    }

    /// Refuses later `shield` calls alone with `error`, as a system that cannot keep a window out, or takes them again
    /// with `None`.
    pub fn set_shield_error(&self, error: Option<UiError>) {
        *lock(&self.shield_error) = error;
    }

    /// Has later `shield` calls find no window titled one of `titles`, as one Qt has not made yet, in place of the
    /// titles set before.
    pub fn set_absent(&self, titles: &[&str]) {
        self.fail(titles, UiError::NoWindow);
    }

    /// Has later `shield` calls of `titles` alone refused with `error`, in place of the titles set before.
    pub fn set_refused(&self, titles: &[&str], error: UiError) {
        self.fail(titles, error);
    }

    /// Has later `shield` calls of `titles` fail with `error`.
    fn fail(&self, titles: &[&str], error: UiError) {
        *lock(&self.failing) = titles.iter().map(|t| ((*t).to_owned(), error)).collect();
    }

    /// The titles kept out of captures now: each shield taken and not since let back in, the latest last.
    #[must_use]
    pub fn shielded(&self) -> Vec<String> {
        lock(&self.shields).clone()
    }

    /// Every call so far, oldest first.
    #[must_use]
    pub fn calls(&self) -> Vec<GuardCall> {
        lock(&self.calls).clone()
    }

    /// Records `call`, then answers with the error the test set, if any.
    fn record(&self, call: GuardCall) -> Result<(), UiError> {
        lock(&self.calls).push(call);
        lock(&self.error).map_or(Ok(()), Err)
    }
}

impl WindowGuard for FakeWindowGuard {
    fn guard_own(&self, spare: &[&str], top: Option<&str>) -> Result<usize, UiError> {
        let spare = spare.iter().map(|s| (*s).to_owned()).collect();
        let call = GuardCall::GuardOwn(spare, top.map(str::to_owned));
        self.record(call)?;
        Ok(self.count.load(Ordering::SeqCst))
    }

    fn shape(&self, title: &str, rects: &[Rect]) -> Result<(), UiError> {
        self.record(GuardCall::Shape(title.to_owned(), rects.to_vec()))
    }

    fn lift_alone(&self, title: &str) -> Result<(), UiError> {
        self.record(GuardCall::LiftAlone(title.to_owned()))
    }

    fn watch_entries(&self, title: &str) -> Result<Watched, UiError> {
        self.record(GuardCall::WatchEntries(title.to_owned()))?;
        let unguarded = self.unguarded.load(Ordering::SeqCst);
        Ok(if unguarded {
            Watched::Unguarded
        } else {
            Watched::Held
        })
    }

    fn unwatch_entries(&self, title: &str) {
        lock(&self.calls).push(GuardCall::UnwatchEntries(title.to_owned()));
    }

    fn lay_under(&self, title: &str, under: &str) -> Result<(), UiError> {
        self.record(GuardCall::LayUnder(title.to_owned(), under.to_owned()))
    }

    fn lay_low(&self, title: &str) -> Result<(), UiError> {
        self.record(GuardCall::LayLow(title.to_owned()))
    }

    fn mark_pages(&self, title: &str) -> Result<(), UiError> {
        self.record(GuardCall::MarkPages(title.to_owned()))
    }

    /// A refusal other than `NoWindow` lets every window of that title back in, as Windows does.
    fn shield(&self, title: &str, on: bool) -> Result<(), UiError> {
        let every = self.record(GuardCall::Shield(title.to_owned(), on)).err();
        let failed = lock(&self.failing)
            .iter()
            .find(|(t, _)| t == title)
            .map(|(_, e)| *e);
        let refused = every.or(failed).or(*lock(&self.shield_error));
        let mut shields = lock(&self.shields);
        if refused != Some(UiError::NoWindow) {
            shields.retain(|t| t != title);
        }
        refused.map_or(Ok(()), Err)?;
        if on {
            shields.push(title.to_owned());
        }
        Ok(())
    }

    fn last_front(&self) -> Option<FocusToken> {
        let front = *lock(&self.front);
        lock(&self.calls).push(GuardCall::LastFront(front));
        front
    }

    fn give_back(&self, keep: Option<&str>) {
        let to = *lock(&self.front);
        let call = GuardCall::GiveBack(keep.map(str::to_owned), to);
        lock(&self.calls).push(call);
    }

    fn cap_lifts(&self, max: u32, window: Duration) {
        lock(&self.calls).push(GuardCall::CapLifts(max, window));
    }

    fn on_scale(&self, told: OnScale) {
        self.scaled.keep(told);
    }
}

/// A backdrop that records each applied material, or refuses while an error is set.
#[derive(Debug, Default)]
pub struct FakeBackdrop {
    applied: Mutex<Vec<(String, BackdropKind, bool)>>,
    error: Mutex<Option<UiError>>,
}

impl FakeBackdrop {
    /// A backdrop with nothing applied.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Every applied title, material and dark flag, oldest first.
    #[must_use]
    pub fn applied(&self) -> Vec<(String, BackdropKind, bool)> {
        lock(&self.applied).clone()
    }

    /// Refuses every later call with `error`, or takes them again with `None`.
    pub fn set_error(&self, error: Option<UiError>) {
        *lock(&self.error) = error;
    }
}

impl Backdrop for FakeBackdrop {
    fn apply(&self, title: &str, kind: BackdropKind, dark: bool) -> Result<(), UiError> {
        if let Some(error) = *lock(&self.error) {
            return Err(error);
        }
        lock(&self.applied).push((title.to_owned(), kind, dark));
        Ok(())
    }
}

#[cfg(test)]
mod tests;
