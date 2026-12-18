//! The notices waiting for the banner and the ones it shows, each shown once until closed or answered; a question that
//! asks with its asker's list shows the first of it in place of Yes (`picks`), kept with it while it shows.

mod picks;

pub(super) use picks::Picks;

use crate::I18n;
use kx_module_api::page::ChoiceSource;
use kx_module_api::{ModuleId, Notice, NoticeAsk, keys};
use picks::wants;
use serde::Serialize;

/// A notice as the banner shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// Names it for Try again, OK, Yes or No.
    pub id: u64,
    /// Its text in the keyboard's language.
    pub text: String,
    /// It offers Try again, as a failed module does.
    pub retry: bool,
    /// Its Yes and No texts when it asks.
    pub ask: Option<Answers>,
}

/// An asking notice's answers, in the keyboard's language.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Answers {
    /// The main button's text.
    pub yes: String,
    /// The other button's text.
    pub no: String,
    /// The values that stand in for Yes, each by its own name; empty for a plain Yes.
    pub picks: Vec<NoticePick>,
}

/// One value a question offers in place of Yes: the value a click sends back, and its own name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NoticePick {
    /// The value, as the asker's list holds it.
    pub value: String,
    /// Its name, which needs no translation.
    pub name: String,
}

/// Notices not yet taken, and the ones the banner shows until the user closes them.
#[derive(Debug, Default)]
pub(crate) struct Notices {
    next: u64,
    waiting: Vec<Notice>,
    open: Vec<Open>,
}

/// A notice the banner shows: its id, and the picks it showed, which alone answer it.
#[derive(Debug)]
struct Open {
    id: u64,
    notice: Notice,
    picks: Vec<NoticePick>,
}

impl Notices {
    /// Queues `notice` unless the same one waits or shows; true when it was queued.
    pub fn push(&mut self, notice: Notice) -> bool {
        let seen = self.waiting.contains(&notice) || self.open.iter().any(|o| o.notice == notice);
        if !seen {
            self.waiting.push(notice);
        }
        !seen
    }

    /// True while a notice waits or shows.
    pub fn held(&self) -> bool {
        !self.waiting.is_empty() || !self.open.is_empty()
    }

    /// The lists the waiting questions ask with, by asker and source, each once.
    pub fn wanted(&self) -> Vec<(ModuleId, ChoiceSource)> {
        let mut wanted = Vec::new();
        for want in self.waiting.iter().filter_map(wants) {
            if !wanted.contains(&want) {
                wanted.push(want);
            }
        }
        wanted
    }

    /// The waiting notices as texts in `i18n`, a question's answers from `picks`, oldest first; they show from now on.
    /// One whose list `picks` lacks, as it came after the read, waits with those after it for its own wake.
    pub fn take(&mut self, i18n: &I18n, picks: &Picks) -> Vec<Shown> {
        let mut shown = Vec::new();
        while let Some(list) = self.waiting.first().and_then(|n| picks.of(n)) {
            let notice = self.waiting.remove(0);
            self.next += 1;
            shown.push(show(self.next, &notice, &list, i18n));
            self.open.push(Open {
                id: self.next,
                notice,
                picks: list,
            });
        }
        shown
    }

    /// The notices shown and not yet closed, as texts in `i18n` with the picks they showed, oldest first.
    pub fn shown(&self, i18n: &I18n) -> Vec<Shown> {
        let show = |o: &Open| show(o.id, &o.notice, &o.picks, i18n);
        self.open.iter().map(show).collect()
    }

    /// True when shown question `id` showed `value` in place of Yes.
    pub fn offers(&self, id: u64, value: &str) -> bool {
        let open = self.open.iter().find(|o| o.id == id);
        open.is_some_and(|o| o.picks.iter().any(|p| p.value == value))
    }

    /// Closes shown notice `id` and gives it back, so the hub answers it as it asks; none when it does not show.
    pub fn close(&mut self, id: u64) -> Option<Notice> {
        let at = self.open.iter().position(|o| o.id == id)?;
        Some(self.open.remove(at).notice)
    }
}

/// Notice `notice`, shown as `id`, with its texts in `i18n` and `picks` in place of Yes.
fn show(id: u64, notice: &Notice, picks: &[NoticePick], i18n: &I18n) -> Shown {
    let answers = |ask: &NoticeAsk| Answers {
        yes: i18n.text(ask.yes),
        no: i18n.text(ask.no),
        picks: picks.to_vec(),
    };
    Shown {
        id,
        text: i18n.notice(notice),
        retry: retry_of(notice).is_some(),
        ask: notice.ask.map(answers),
    }
}

/// The notices of a module that did not start or stopped, which offer Try again.
const RETRIED: [&str; 2] = [keys::MODULE_FAILED, keys::MODULE_LOCKED];

/// The module Try again restarts: only a failed module's notice offers it.
pub(super) fn retry_of(notice: &Notice) -> Option<ModuleId> {
    notice.module.filter(|_| RETRIED.contains(&notice.key))
}

#[cfg(test)]
mod tests;
