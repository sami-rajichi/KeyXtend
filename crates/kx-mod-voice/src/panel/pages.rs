//! Moving between the panel's pages: Back, up one folder, to where a cloud page was opened from or from Compare's
//! Summary, and showing a page afresh with what it needs read.

use kx_module_api::ports::VoiceTab;

use super::typing::Typed;
use super::{Do, Page, Panel, wrap};

impl Panel {
    /// Back: up one folder in the folder list, a card to where it was opened, a key page to the Cloud page, the Summary
    /// to Compare, else home; leaving Compare stops it.
    pub(super) fn back(&mut self) -> Vec<Do> {
        match self.page {
            Some(Page::Folders) => self.up(),
            Some(Page::Card) if self.cloud.from_lines => self.go(Page::Lines),
            Some(Page::Card | Page::Lines) => self.go(Page::Tab(VoiceTab::Cloud)),
            Some(Page::Tab(VoiceTab::Compare)) if self.summary.is_some() => {
                self.summarise(false);
                Vec::new()
            }
            Some(Page::Tab(_)) => {
                let mut out = wrap(self.compare.cancel());
                self.compare.reset();
                out.extend(self.go(Page::Home));
                out
            }
            Some(Page::Home) | None => Vec::new(),
        }
    }

    /// Shows `page` afresh, with what it needs read; a Paste or test waited for is dropped, and each find line lets go,
    /// keeping its chip and text. Compare's next opening ticks its local picks again.
    pub(super) fn go(&mut self, page: Page) -> Vec<Do> {
        (self.page, self.summary) = (Some(page), None);
        self.find.release();
        self.picks.leave();
        (self.at, self.note, self.asked, self.hold) = (0, None, None, None);
        self.ticks.clear();
        self.cloud.next();
        (self.cloud.refused, self.cloud.refused_model) = (None, None);
        self.cloud.typed = Typed::default();
        match page {
            Page::Tab(VoiceTab::Models) => {
                vec![Do::Scan]
            }
            Page::Tab(VoiceTab::Device | VoiceTab::Options) => vec![Do::Devices],
            Page::Folders => {
                (self.browse, self.dirs) = (None, Vec::new());
                Vec::new()
            }
            Page::Lines => {
                self.cloud.dots = 0;
                let shown = self.cloud.shown.clone();
                shown.map(Do::Dots).into_iter().collect()
            }
            Page::Home | Page::Card | Page::Tab(_) => Vec::new(),
        }
    }

    /// Shows Compare's Summary from its first page, letting go of Compare's search line; on false, Compare's list again
    /// on the page it left.
    pub(crate) fn summarise(&mut self, on: bool) {
        self.picks.find.release();
        let at = if on {
            self.summary = Some(self.at);
            0
        } else {
            self.summary.take().unwrap_or(self.at)
        };
        (self.at, self.hold) = (at, None);
    }
}
