//! The About page (P14): the version's card, which does Look now where the copy looks for new versions, and the words of
//! its rows. The app hands over what the page tells. Its keys open web pages through the app, which alone holds the
//! addresses, and the folder of the licences; none changes a setting.

use super::folder::{self, apart};
use super::held::Listed;
use super::pages::{Placed, Spot};
use super::rows::{self, Cx, RowView};
use crate::hub::Hub;
use crate::i18n::keys::{MODULE, SET_ABOUT_BROWSER, SET_ABOUT_FAILED};
use crate::i18n::spelled;
use kx_module_api::page::{Action, Control, Row, SubPage};
use kx_module_api::ports::{LINK_SCHEME, LinkError};
use serde::Serialize;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

/// The module whose name is the app's own.
const APP: &str = "kernel";
/// The thread that hands a page to the browser.
const PAGE_THREAD: &str = "kx-page";

/// The web pages the About page may open, which the app holds: a key asks by its act alone, never by an address.
pub trait Pages: Send + Sync {
    /// The address behind `page`, for its row; `None` for an act that opens no page.
    fn address(&self, page: Action) -> Option<&str>;

    /// Opens `page` in the user's browser; it may wait on the system.
    ///
    /// # Errors
    /// Why the system did not open it, or `Unavailable` for an act that opens no page.
    fn open(&self, page: Action) -> Result<(), LinkError>;
}

/// What the About page tells of this copy.
pub struct About {
    /// The version it was built with.
    pub version: String,
    /// No release was made of it, so the page calls it a development build.
    pub unreleased: bool,
    /// Who makes the app.
    pub maker: String,
    /// The folder with the licences of the parts by others.
    pub licences: PathBuf,
    /// The web pages its keys open.
    pub pages: Box<dyn Pages>,
}

/// The card the page starts with: the app's name, its version with what Look now does or why it cannot, and Look now's
/// row where the copy has one.
#[derive(Serialize)]
pub(super) struct Card {
    name: String,
    said: String,
    look: Option<RowView>,
}

/// True while `spot` shows the page.
fn open(spot: &Spot) -> bool {
    matches!(&spot.sub, Some(o) if o.sub == SubPage::About)
}

/// The slots the card takes: one once the app told `about`, else none.
pub(super) const fn slots(about: Option<&Arc<About>>) -> usize {
    if about.is_some() { 1 } else { 0 }
}

/// True when `placed` is Look now, which the card does itself.
fn looks(placed: &Placed<'_>) -> bool {
    matches!(placed.row.control, Control::Button(Action::LookNow))
}

/// The rows under the card: all `placed` ones but the card's own; all of them while `card`, its slots, is 0.
pub(super) fn under<'a>(placed: &[Placed<'a>], card: usize) -> Vec<Placed<'a>> {
    let own = |p: &&Placed<'_>| card == 0 || !looks(p);
    placed.iter().filter(own).copied().collect()
}

/// The page's card, when `spot` shows the page and range `on` of its items starts with it.
pub(super) fn card(
    cx: &Cx<'_>,
    spot: &Spot,
    placed: &[Placed<'_>],
    on: &Range<usize>,
) -> Option<Card> {
    let about = cx.about.filter(|_| open(spot) && on.start == 0)?;
    let look = placed.iter().find(|p| looks(p)).map(|p| rows::row(cx, *p));
    let version = cx.t.about_version(&about.version, about.unreleased);
    let note = look.as_ref().and_then(RowView::told);
    Some(Card {
        name: cx.t.name_of(MODULE, APP),
        said: note.map_or_else(|| version.clone(), |n| cx.t.about_said(&version, n)),
        look,
    })
}

/// The rows in range `on` of the page's items, the card the first of them.
pub(super) fn shown(cx: &Cx<'_>, placed: &[Placed<'_>], on: &Range<usize>) -> Vec<RowView> {
    let card = slots(cx.about);
    let (from, to) = (on.start.saturating_sub(card), on.end.saturating_sub(card));
    let rows = under(placed, card);
    let on = rows.get(from..to).unwrap_or_default();
    on.iter().map(|p| rows::row(cx, *p)).collect()
}

/// Gives the footer the page's own note while `spot` shows it: pages open in the browser, with their icon, where one of
/// `rows` opens one, or that one did not, with the warning icon; none where no row changes a setting either.
pub(super) fn note(cx: &Cx<'_>, spot: &Spot, rows: &[RowView], foot: &mut Listed) {
    let opens = rows.iter().find_map(|r| r.action().filter(|a| web(cx, *a)));
    if !open(spot) || (opens.is_none() && rows.iter().any(RowView::switches)) {
        return;
    }
    let icons = &cx.themes.icons.settings;
    let here = |m: &Action| web(cx, *m) && rows.iter().any(|r| r.action() == Some(*m));
    let (key, icon) = if cx.missed.is_some_and(|m| here(&m)) {
        (SET_ABOUT_FAILED, Some(&icons.lists.bad))
    } else {
        (
            SET_ABOUT_BROWSER,
            opens.and_then(|a| icons.acts.get(&spelled(a))),
        )
    };
    foot.note = Some(opens.map_or_default(|_| cx.t.text(key)));
    foot.note_icon = icon.cloned();
}

/// The address behind `act`, which the app alone holds; `None` for an act that opens no web page.
fn page<'a>(cx: &Cx<'a>, act: Action) -> Option<&'a str> {
    cx.about?.pages.address(act)
}

/// True for an act that opens a web page.
pub(super) fn web(cx: &Cx<'_>, act: Action) -> bool {
    page(cx, act).is_some()
}

/// `row`'s name and hint with the maker and its page's address in them; `None` for a row of another page.
pub(super) fn said(cx: &Cx<'_>, row: &Row) -> Option<(String, String)> {
    row.sub.filter(|s| *s == SubPage::About)?;
    let maker = cx.about.map_or("", |a| a.maker.as_str());
    let opens = rows::action(&row.control).and_then(|act| address(cx, act));
    let told = opens.unwrap_or_default();
    Some(cx.t.about_row(row.section, &row.key, maker, told))
}

/// The address `act` opens as people read it, without its scheme and last slash.
fn address<'a>(cx: &Cx<'a>, act: Action) -> Option<&'a str> {
    let bare = |a: &'a str| a.trim_start_matches(LINK_SCHEME).trim_end_matches('/');
    page(cx, act).map(bare)
}

/// The icon at the start of `row`, when it sits on this page.
pub(super) fn icon(cx: &Cx<'_>, row: &Row) -> Option<String> {
    row.sub.filter(|s| *s == SubPage::About)?;
    cx.themes.icons.settings.about.get(&row.key).cloned()
}

/// What `row`'s line says once its page or folder did not open: the page's address alone, to type by hand, as the
/// footer says what happened, or that its folder did not open.
pub(super) fn missed(cx: &Cx<'_>, row: &Row) -> Option<String> {
    let act = rows::action(&row.control).filter(|a| cx.missed == Some(*a))?;
    let page = address(cx, act).map(str::to_owned);
    page.or_else(|| folder::missed(cx, act))
}

/// What readers hear on `row` once its page did not open: that it did not, with its address.
pub(super) fn heard(cx: &Cx<'_>, row: &Row) -> Option<String> {
    let act = rows::action(&row.control).filter(|a| cx.missed == Some(*a))?;
    address(cx, act).map(|a| cx.t.about_missed(a))
}

impl Hub {
    /// Takes what the About page tells from the app, before the window first opens.
    pub fn set_about(&self, about: About) {
        self.window().about = Some(Arc::new(about));
    }

    /// Opens `page` in the browser, on a thread of its own; a press while one opens is ignored, so a double tap opens
    /// one tab. True when it was asked for; a page that did not open says so on its row.
    pub(super) fn settings_page_open(self: &Arc<Self>, page: Action) -> bool {
        let Some(about) = self.window().about.clone() else {
            tracing::warn!("the web pages are not known, so none can open");
            return false;
        };
        let hub = Arc::clone(self);
        apart(&self.window.opening, PAGE_THREAD, move || {
            if let Err(e) = about.pages.open(page) {
                tracing::warn!(error = %e, ?page, "a web page did not open");
                hub.settings_missed(page);
            }
        })
    }

    /// Shows the folder of the licences of the parts by others in the file manager; true when it started.
    pub(super) fn settings_licences_show(self: &Arc<Self>) -> bool {
        let folder = self.window().about.as_ref().map(|a| a.licences.clone());
        self.settings_show(folder, Action::Licences)
    }
}
