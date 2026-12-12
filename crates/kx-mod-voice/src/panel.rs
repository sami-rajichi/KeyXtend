//! The Voice panel's state (design "The gear and the Voice panel"): the page, its paging by the ui's rows, the rows
//! ticked, the questions and the note band, beside the models folder, the downloads and Compare. A click changes it
//! and says what the actor does next, as `Do`s; `view` draws it with the facts the actor holds.

mod act;
mod clicks;
mod cloud;
mod device;
mod find;
mod folders;
mod history;
mod lines;
mod models;
mod opening;
pub mod options;
mod pages;
mod picks;
mod rows;
mod texts;
mod trial;
mod typing;

pub use act::{Check, Do};
pub(crate) use cloud::Clouds;
pub(crate) use find::Find;
use picks::Picks;

use std::path::PathBuf;

use kx_module_api::Redacted;
use kx_module_api::ports::{
    BarHint, CardId, DevicePick, Fingerprint, ModelChip, SetTexts, VoicePage, VoiceTab,
};

use crate::VoiceSettings;
use crate::compare::{Act, Compare};
use crate::fetch::Fetches;
use crate::folder::{Folder, Stock};
use crate::history::Asked;
use crate::view::Facts;

/// A page of the panel.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// The home list.
    Home,
    /// A page the home list opens.
    Tab(VoiceTab),
    /// The folder list, to pick the models folder.
    Folders,
    /// The shown service's card.
    Card,
    /// The shown service's key page.
    Lines,
}

/// A model on the Models page: a row of the table by its id, or an other file by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// A row of the table.
    Row(String),
    /// A file no row names.
    File(String),
}

/// What a shown row stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    Model(Choice),
    Device(DevicePick),
    Score(Fingerprint),
    Text(u64),
    Opt(usize),
    Dir(PathBuf),
    /// A service on the Cloud page, by its id.
    Service(String),
    /// A cloud model, by its service's id and the id a pick names, redacted as a typed Other id is the user's.
    Cloud {
        service: String,
        model: Redacted<String>,
    },
    /// A row a click does nothing on, as a model's turn while Compare runs.
    Plain,
}

/// The panel's state; it is closed until `open`.
#[derive(Clone, Debug, Default)]
pub struct Panel {
    pub(crate) page: Option<Page>,
    /// Rows a page shows, the ui's `page_rows` once it tells them; 0 counts as 1.
    pub(crate) rows: usize,
    /// The shown page of the list, or the one holding `hold`.
    pub(crate) at: usize,
    /// The row kept on screen until the page turns, the find row changes or another page opens: an option a stepper or
    /// chip click moved, or the choice Models opened on.
    pub(crate) hold: Option<Key>,
    pub(crate) ticks: Vec<Key>,
    /// What each row of the last view stands for.
    pub(crate) shown: Vec<Key>,
    pub(crate) note: Option<BarHint>,
    pub(crate) asked: Option<Asked>,
    /// The page, rows and find chips the flow last drew, and the rounds since they last changed and of the latest view,
    /// so a row or chip click names what it saw; a tick or a download's progress keeps them.
    pub(crate) face: (Option<Page>, Vec<Key>, Vec<ModelChip>),
    pub(crate) rounds: (u32, u32),
    /// The row a first download waits on while the folder question shows.
    pub(crate) offer: Option<String>,
    /// The row a download waits on while the folder is read, as a copy may be there under another name.
    pub(crate) waiting: Option<String>,
    /// The folder being made.
    pub(crate) making: Option<PathBuf>,
    /// The folder list's folder; `None` at the drives.
    pub(crate) browse: Option<PathBuf>,
    /// The folder list folder's subfolders.
    pub(crate) dirs: Vec<String>,
    /// The card being checked and its warm-up's percent.
    pub(crate) checking: Option<(CardId, u8)>,
    /// `recheck` waits for the running check, dictation or Compare to end.
    pub(crate) queued: bool,
    pub(crate) folder: Folder,
    pub(crate) fetches: Fetches,
    pub(crate) compare: Compare,
    pub(crate) cloud: Clouds,
    /// The Models page's find row.
    pub(crate) find: Find,
    /// Compare's find row and what its ticks are for.
    pub(crate) picks: Picks,
    /// The ui's set texts per language, as it last told them.
    pub(crate) sets: Vec<SetTexts>,
    /// While Compare's Summary shows in place of its own page, the page of Compare's list it left, which Back returns
    /// to; another page closes it.
    pub(crate) summary: Option<usize>,
}

impl Panel {
    /// A closed panel over the folder `settings` name.
    #[must_use]
    pub fn new(settings: &VoiceSettings) -> Self {
        Self {
            folder: Folder::new(&settings.models_dir),
            ..Self::default()
        }
    }

    /// Opens it on the home list; the reads its page needs follow.
    pub fn open(&mut self) -> Vec<Do> {
        if self.page.is_some() {
            return Vec::new();
        }
        self.go(Page::Home)
    }

    /// The page shown, while open.
    #[must_use]
    pub fn page(&self) -> Option<Page> {
        self.page
    }

    /// The models folder.
    #[must_use]
    pub fn folder(&self) -> &Folder {
        &self.folder
    }

    /// The downloads.
    #[must_use]
    pub fn fetches(&self) -> &Fetches {
        &self.fetches
    }

    /// Compare, whose recording the bar shows while it runs.
    #[must_use]
    pub fn compare(&self) -> &Compare {
        &self.compare
    }

    /// What serves each language, from the folder and `facts`; the flow's `Supply`.
    #[must_use]
    pub fn stock<'a>(&'a self, facts: &Facts<'a>) -> Stock<'a> {
        Stock {
            settings: facts.settings,
            folder: &self.folder,
            devices: facts.devices,
            checks: facts.checks,
            clips: facts.clips,
        }
    }

    /// Notes a page the flow told (each `Out::View`, after `view`), so a row or chip click names what it saw.
    pub fn told(&mut self, page: &VoicePage) {
        let face = (
            self.page.filter(|_| page.panel.is_some()),
            self.shown.clone(),
            find::drawn(page),
        );
        if self.face != face {
            self.face = face;
            self.rounds.0 = page.round;
        }
        self.rounds.1 = page.round;
    }

    /// Follows `[voice]` after a change: a new models folder is read, and a picked card gets the check it lacks.
    pub fn follow(&mut self, facts: &Facts<'_>) -> Vec<Do> {
        if self.folder.follow(&facts.settings.models_dir) {
            self.waiting = None;
            return vec![Do::Scan];
        }
        self.recheck(facts)
    }

    /// The model file was not found (`Out::Lost`): the folder is read again.
    #[must_use]
    pub fn lost(&self) -> Vec<Do> {
        vec![Do::Scan]
    }

    /// Closes the panel, stopping Compare; a Paste or key test waited for is dropped.
    pub fn close(&mut self) -> Vec<Do> {
        let mut out = wrap(self.compare.cancel());
        self.compare.reset();
        (self.page, self.offer, self.asked) = (None, None, None);
        self.cloud.reset();
        (self.find, self.picks) = (Find::default(), Picks::default());
        out.push(Do::Close);
        out
    }
}

/// Compare's effects as the actor's.
fn wrap(acts: Vec<Act>) -> Vec<Do> {
    acts.into_iter().map(Do::Compare).collect()
}

#[cfg(test)]
pub(crate) mod rig;
#[cfg(test)]
mod tests;
