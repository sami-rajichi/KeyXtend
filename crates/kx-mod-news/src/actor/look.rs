//! One look, off the actor: what it found is told, or logged by its kind alone, and a press of Look now is always
//! answered; and the page the banner's button opens.

use std::cmp::Ordering;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use kx_module_api::ports::{AppVersion, Looking, NewsError};
use kx_module_api::{Mono, Notice, NoticeArg, NoticeAsk, args, keys};
use toml::Value;

use super::{Actor, Job, Msg};
use crate::manifest::ID;
use crate::plan::NEVER;
use crate::settings::{LOOKED_AT_KEY, Look};

impl Actor {
    /// The user asks for a look: it starts, or the one under way answers; the press waits for its words.
    pub(super) fn press(&mut self) {
        self.said().pressed = Some(self.now());
        self.publish(&Looking { on: true });
        self.look();
    }

    /// True when a restart of the module left a press without its answer. One older than a look lasts was left by the
    /// feature's own switch, so it is dropped.
    pub(super) fn cut_off(&self) -> bool {
        let longest = self.settings.ask(&self.table).deadline_ms();
        let longest = Duration::from_millis(longest.into());
        let now = self.now();
        let mut said = self.said();
        let young = |at: &Mono| now.saturating_since(*at) <= longest;
        said.pressed = said.pressed.filter(young);
        said.pressed.is_some()
    }

    /// Looks on a thread of its own, unless a look is under way, whose answer then serves this one too.
    pub(super) fn look(&mut self) {
        if std::mem::replace(&mut self.looking, true) {
            return;
        }
        self.said().tried = Some(self.now());
        let (news, ask) = (Arc::clone(&self.ports.news), self.settings.ask(&self.table));
        if !self.spawn(move || Some(Msg::Looked(news.look(&ask)))) {
            self.looked(Err(NewsError::Gone));
        }
    }

    /// The look ended: its answer is told, and one that read the page starts the wait for the next. After a no that
    /// came meanwhile it tells nothing.
    pub(super) fn looked(&mut self, found: Result<AppVersion, NewsError>) {
        self.looking = false;
        let by_hand = self.said().pressed.take().is_some();
        if by_hand {
            self.publish(&Looking { on: false });
        }
        let on = self.settings.look == Look::On;
        if !(on || by_hand) {
            return;
        }
        match found {
            Ok(version) => {
                self.settings.looked_at = self.now_s().max(NEVER);
                self.save(LOOKED_AT_KEY, Value::from(self.settings.looked_at));
                let next = self.now().saturating_add(self.settings.every());
                self.next = on.then_some(next);
                self.found(version, by_hand);
            }
            Err(error) => {
                tracing::info!(%error, "a look for a new version read none");
                if by_hand {
                    self.say(keys::NEWS_UNREACHED);
                }
            }
        }
    }

    /// The page names `version`: a newer one is told once a run of the app, and a look `by_hand` always gets its words.
    fn found(&self, version: AppVersion, by_hand: bool) {
        match version.cmp(&self.mine) {
            Ordering::Greater => {
                tracing::info!("the page names a newer version");
                let told = self.said().told;
                if by_hand || told.is_none_or(|t| version > t) {
                    self.said().told = told.max(Some(version));
                    self.newer(version);
                }
                return;
            }
            Ordering::Equal => tracing::info!("this copy is the newest version"),
            Ordering::Less => tracing::info!("the page names an older version than this copy"),
        }
        if by_hand {
            self.say(keys::NEWS_NEWEST);
        }
    }

    /// Raises the banner that names `version` by its numbers and offers the page.
    fn newer(&self, version: AppVersion) {
        let mut notice = Notice {
            ask: Some(&NoticeAsk::OPEN_CLOSE),
            ..Notice::about(keys::NEWS_NEWER, ID)
        };
        let numbers = NoticeArg::Text(version.to_string());
        notice.args.push((args::VERSION, numbers));
        self.publish(&notice);
    }

    /// Opens the table's page in the browser, and tells the user when it does not open.
    pub(super) fn open(&self) {
        let (web, page) = (Arc::clone(&self.ports.web), self.table.page.clone());
        let open = move || {
            let error = web.open(&page).err()?;
            tracing::warn!(%error, "the download page did not open");
            Some(Msg::PageFailed)
        };
        if !self.spawn(open) {
            self.say(keys::NEWS_PAGE_FAILED);
        }
    }

    /// Runs `work` on a thread of its own, which sends back what it gives or its panic; false when no thread starts. A
    /// stopped actor never reads it, so a late end tells nothing.
    fn spawn(&self, work: impl FnOnce() -> Option<Msg> + Send + 'static) -> bool {
        let back = self.ports.back.clone();
        let job: Job = Box::new(move || {
            let end = catch_unwind(AssertUnwindSafe(work));
            if let Some(msg) = end.unwrap_or_else(|panic| Some(Msg::Broke(panic))) {
                let _ = back.send(msg);
            }
        });
        (self.ports.spawn)(job)
    }
}
