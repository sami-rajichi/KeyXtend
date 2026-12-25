//! Which rows stand on which page of Settings, by the owners' page files: those of a section or a sub-page by their
//! order, so many slots to a page, as kx-ui's `hub/settings/pages.rs` fills them; and what a row's control does.

use std::sync::LazyLock;

use kx_module_api::page::{Action, Control, Page, Row, SIGN_IN, Section, Style, SubPage};
use toml::Table;

/// Every owner's page file.
const PAGES: [(&str, &str); 12] = [
    (
        "kernel",
        include_str!("../../../../../crates/kx-kernel/settings-page.toml"),
    ),
    (
        "ui",
        include_str!("../../../../../crates/kx-ui/settings-page.toml"),
    ),
    (
        "keyboard",
        include_str!("../../../../../crates/kx-mod-keyboard/settings-page.toml"),
    ),
    (
        "mouse",
        include_str!("../../../../../crates/kx-mod-mouse/settings-page.toml"),
    ),
    (
        "scroll",
        include_str!("../../../../../crates/kx-mod-scroll/settings-page.toml"),
    ),
    (
        "news",
        include_str!("../../../../../crates/kx-mod-news/settings-page.toml"),
    ),
    (
        "predict",
        include_str!("../../../../../crates/kx-mod-predict/settings-page.toml"),
    ),
    (
        "clipboard",
        include_str!("../../../../../crates/kx-mod-clipboard/settings-page.toml"),
    ),
    (
        "vault",
        include_str!("../../../../../crates/kx-mod-vault/settings-page.toml"),
    ),
    (
        "selection",
        include_str!("../../../../../crates/kx-mod-selection/settings-page.toml"),
    ),
    (
        "voice",
        include_str!("../../../../../crates/kx-mod-voice/settings-page.toml"),
    ),
    (
        "snip",
        include_str!("../../../../../crates/kx-mod-snip/settings-page.toml"),
    ),
];
/// The owner that the rows of the features page carry, and its features as that page lists them: the app's modules in
/// the order it adds them, without the essential ones and without the look for news, which a test build has not.
pub const FEATURES: &str = "features";
pub const LISTED: [&str; 9] = [
    "mouse",
    "scroll",
    "power",
    "predict",
    "clipboard",
    "vault",
    "selection",
    "voice",
    "snip",
];
/// The rows of the page Keyboard parts, which draws them itself: what one may hide, then the row that opens it.
pub const PARTS: [&str; 4] = ["ui.sizes", "ui.mode", "ui.word_menu", "keyboard.side"];
/// kx-ui's shipped settings, and the slots of a page in them.
const DEFAULTS: &str = include_str!("../../../../../crates/kx-ui/defaults.toml");
const SLOTS: &str = "page_rows";

/// Every row's owner and key, joined by a dot, with the row.
pub fn all() -> impl Iterator<Item = (&'static str, &'static Row)> {
    ROWS.iter().map(|(id, row)| (id.as_str(), row))
}

/// Every row by its owner and key, joined by a dot.
static ROWS: LazyLock<Vec<(String, Row)>> = LazyLock::new(|| {
    let all = PAGES.iter().flat_map(|(owner, text)| {
        let page = Page::parse(text).map_or_default(|p| p.rows);
        let named = move |row: Row| (format!("{owner}.{}", row.key), row);
        page.into_iter().map(named)
    });
    all.collect()
});

/// The slots a page holds.
static PER: LazyLock<usize> = LazyLock::new(|| {
    let table = DEFAULTS.parse::<Table>().ok();
    let rows = table.and_then(|t| t.get(SLOTS)?.as_integer());
    rows.and_then(|n| usize::try_from(n).ok()).unwrap_or(1)
});

/// The row `id`, its owner and key.
pub fn row(id: &str) -> Option<&'static Row> {
    ROWS.iter().find(|(own, _)| own == id).map(|(_, row)| row)
}

/// How many rows all page files have.
#[cfg(test)]
pub fn count() -> usize {
    ROWS.len()
}

/// Refuses the row `id` when a click on it acts outside the test build: the start at sign-in, a folder, the browser, the
/// look for news, and Quit, which ends it.
pub fn stays(id: &str) -> Result<(), String> {
    let out = row(id).is_some_and(|r| match r.control {
        Control::Button(act) => match act {
            Action::ResetSize | Action::Backup | Action::VoicePanel | Action::SnipPanel => false,
            Action::SettingsFolder
            | Action::Quit
            | Action::LookNow
            | Action::MakerPage
            | Action::Website
            | Action::ProblemPage
            | Action::Licences => true,
        },
        _ => r.key == SIGN_IN,
    });
    if out {
        Err(format!(
            "a click on the row {id} would act outside the test build"
        ))
    } else {
        Ok(())
    }
}

/// Where Settings stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stand {
    /// The section lit in its list.
    pub section: Section,
    /// Its Advanced page shows.
    pub advanced: bool,
    /// The sub-page open over it.
    pub sub: Option<SubPage>,
    /// The page shown, from 0.
    pub page: usize,
}

impl Stand {
    /// The first page of `section`; Settings opens on that of the first one.
    pub fn at(section: Section) -> Self {
        Self {
            section,
            advanced: false,
            sub: None,
            page: 0,
        }
    }

    /// It shows the page Keyboard parts.
    pub fn parts(&self) -> bool {
        self.sub == Some(SubPage::Parts)
    }

    /// Everything on its pages with the slots each takes, a choice's cards `span`; nothing for another sub-page that draws
    /// its own parts.
    fn items(&self, span: usize) -> Vec<(String, usize)> {
        let slots = |row: &Row| match row.style {
            Some(Style::Cards) => span,
            Some(Style::Keys) => 1 + span,
            _ => 1,
        };
        let on = |row: &Row| match self.sub {
            Some(sub) => row.sub == Some(sub),
            None => {
                row.sub.is_none() && row.section == self.section && row.advanced == self.advanced
            }
        };
        let mut rows: Vec<_> = ROWS.iter().filter(|(_, row)| on(row)).collect();
        rows.sort_by_key(|(_, row)| row.order);
        let rows = rows.into_iter().map(|(id, row)| (id.clone(), slots(row)));
        match self.sub {
            Some(SubPage::Features) => {
                let all = LISTED.iter().map(|id| (format!("{FEATURES}.{id}"), 1));
                all.collect()
            }
            Some(SubPage::Parts) => PARTS.map(|id| (id.to_string(), 1)).to_vec(),
            // About's card stands over its rows and has Look now on it.
            Some(SubPage::About) => {
                let looks = |id: &str| {
                    let act = row(id).map(|r| &r.control);
                    matches!(act, Some(Control::Button(Action::LookNow)))
                };
                let under = rows.filter(|(id, _)| !looks(id));
                [(String::new(), 1)].into_iter().chain(under).collect()
            }
            _ => rows.collect(),
        }
    }

    /// Its pages, each with its rows and the slot each begins at.
    fn pages(&self, span: usize) -> Vec<Vec<(String, usize)>> {
        let (mut pages, mut used) = (vec![Vec::new()], 0);
        for (id, size) in self.items(span) {
            if used > 0 && used + size > *PER {
                pages.push(Vec::new());
                used = 0;
            }
            if let Some(page) = pages.last_mut() {
                page.push((id, used));
            }
            used += size;
        }
        pages
    }

    /// The rows of the page shown, by owner and key, each with the slot it begins at; a choice's cards take `span`.
    pub fn rows(&self, span: usize) -> Vec<(String, usize)> {
        self.pages(span).swap_remove(self.page)
    }

    /// Turns the page, back or on; at an end it stays.
    pub fn turn(&mut self, on: bool, span: usize) {
        let last = self.pages(span).len() - 1;
        self.page = if on {
            (self.page + 1).min(last)
        } else {
            self.page.saturating_sub(1)
        };
    }

    /// Opens what the row `id` opens, if anything.
    pub fn open(&mut self, id: &str) {
        if let Some(Control::Opens(sub) | Control::List(sub)) = row(id).map(|r| &r.control) {
            (self.sub, self.page) = (Some(*sub), 0);
        }
    }
}
