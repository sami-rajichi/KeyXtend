//! The window's one view (ADR-0063): the header, the rail, the section's main or Advanced page or an open sub-page,
//! the rows of the page shown, the pager and the footer's note, every word in the keyboard's language. QML only draws
//! it.

use super::State;
use super::about::{self, Card};
use super::arrange::{self, ArrangeView};
use super::features::{self, Among, FeatureRow};
use super::held::{self, Listed};
use super::notes::{Notes, notes};
use super::pages::{self, Opened, Placed, Room, Spot};
use super::parts::{self, PartsView};
use super::rows::{self, Cx, RowView};
use super::translate::{self, TranslateView};
use crate::I18n;
use crate::i18n::keys::{
    PAGE_BACK, PAGE_ON, RETRY, SET_ADVANCED, SET_APPS_OPEN, SET_BACK, SET_CLOSE, SET_ENDING_NEW,
    SET_GRIP, SET_MINIMISE, SET_REMOVE,
};
use crate::i18n::spelled;
use kx_module_api::page::{Section, SubPage};
use kx_module_api::ports::{FaceShortcut, Feature, OwnerSection};
use serde::Serialize;
use std::iter;
use std::ops::Range;

/// What the window draws.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Plain data for QML: each flag is one fact the window draws."
)]
pub(super) struct View {
    rtl: bool,
    rail: Vec<RailItem>,
    section: Section,
    title: String,
    /// The header's line: the window's name, then the section's.
    header: String,
    advanced: bool,
    has_advanced: bool,
    sub: Option<SubView>,
    /// The card the About page starts with.
    about: Option<Card>,
    rows: Vec<RowView>,
    features: Vec<FeatureRow>,
    arrange: Option<ArrangeView>,
    parts: Option<PartsView>,
    translate: Option<TranslateView>,
    /// An open list sub-page's list, footer actions and note icon.
    #[serde(flatten)]
    listed: Listed,
    /// The page shown, from 0, and how many there are.
    page: usize,
    pages: usize,
    page_text: String,
    read_only: bool,
    #[serde(flatten)]
    notes: Notes,
    names: Names,
}

/// A rail button: its section, its icon's key in the theme's Settings icons, its name, and whether it is lit.
#[derive(Serialize)]
struct RailItem {
    id: Section,
    icon: String,
    name: String,
    on: bool,
}

/// The open sub-page and its name, the opening row's.
#[derive(Serialize)]
struct SubView {
    id: SubPage,
    name: String,
}

/// The page's and the header's buttons' names.
#[derive(Serialize)]
struct Names {
    advanced: String,
    back: String,
    previous: String,
    next: String,
    retry: String,
    remove: String,
    #[serde(flatten)]
    head: Head,
}

/// The header's buttons' names, which QML also reads before the desk, so they are never empty.
#[derive(Serialize)]
pub(super) struct Head {
    minimise: String,
    close: String,
    grip: String,
}

/// The view where `s` stands over `owners`, its rows filling pages as `cx.room` holds them, with the features, the
/// tiles or the parts of an open sub-page.
#[must_use]
pub(super) fn of(cx: &Cx<'_>, owners: &[OwnerSection], s: &State) -> View {
    let (t, spot) = (cx.t, &s.spot);
    let placed = pages::at(owners, spot);
    let items = Items::of(owners, s, cx.known);
    let (all, page) = paged(spot, &placed, items, cx.room, t);
    let on = all.get(page).cloned().unwrap_or_default();
    let arrange = arrange::view(cx, owners, s, on.clone());
    let mut listed = held::view(cx, owners, s, on.clone());
    let translate = translate::view(cx, owners, s, on.clone());
    let about = about::card(cx, spot, &placed, &on);
    let (rows, features) = shown(cx, spot.sub.as_ref(), &placed, &s.features, on);
    about::note(cx, spot, &rows, &mut listed);
    let pages = all.len();
    let parts = parts::view(cx, owners, s);
    let read_only = placed.iter().any(|p| rows::locked(cx, *p))
        || parts.as_ref().is_some_and(PartsView::read_only);
    let note = listed.note.take();
    View {
        rtl: t.lang().rtl,
        rail: rail(cx, spot.section),
        section: spot.section,
        title: t.set_section(spot.section),
        header: t.set_header(&t.set_section(spot.section)),
        advanced: spot.advanced,
        has_advanced: pages::has_advanced(owners, spot.section),
        sub: spot.sub.as_ref().map(|o| opened(t, spot.section, o)),
        about,
        rows,
        features,
        arrange,
        parts,
        translate,
        listed,
        page,
        pages,
        page_text: t.page(page + 1, pages),
        read_only,
        notes: notes(t, note, read_only),
        names: names(cx),
    }
}

/// How many items an open sub-page lists: the features, Arrange's tiles, a list's rows, or Translate into's languages;
/// and About's card, which fills a slot before its rows.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Items {
    pub features: usize,
    pub tiles: usize,
    pub list: usize,
    pub langs: usize,
    pub card: usize,
}

impl Items {
    /// The items of the sub-page open at `s` over `owners`, Arrange's tiles among the `known` shortcuts.
    pub fn of(owners: &[OwnerSection], s: &State, known: &[FaceShortcut]) -> Self {
        Self {
            features: s.features.len(),
            tiles: arrange::count(owners, s, known),
            list: held::count(owners, s),
            langs: translate::count(owners, s),
            card: about::slots(s.about.as_ref()),
        }
    }
}

/// The pages of the list at `spot` as `room` fills them, each the range of its items, and the page shown, which stays
/// within them; a row with a note in `t`'s words takes its band's slots too, a feature one slot, and a tile one place.
#[must_use]
pub(super) fn paged(
    spot: &Spot,
    placed: &[Placed<'_>],
    items: Items,
    room: Room<'_>,
    t: &I18n,
) -> (Vec<Range<usize>>, usize) {
    let filled = |p: &Placed<'_>| {
        let noted = t.set_aside(p.row.section, &p.row.key).is_some();
        room.filled(p, noted)
    };
    let (sizes, per): (Vec<usize>, usize) = match spot.sub.as_ref().map(|o| o.sub) {
        Some(SubPage::Features) => (vec![1; items.features], room.per),
        Some(SubPage::Arrange) => (vec![1; items.tiles], room.tiles),
        Some(SubPage::Apps | SubPage::Endings) => (vec![1; items.list], room.per),
        Some(SubPage::Translate) => (vec![1; items.langs], room.langs),
        Some(SubPage::About) => {
            let card = iter::repeat_n(1, items.card);
            let rows = about::under(placed, items.card);
            (card.chain(rows.iter().map(filled)).collect(), room.per)
        }
        Some(SubPage::Parts) => (Vec::new(), room.per),
        None => (placed.iter().map(filled).collect(), room.per),
    };
    let all = pages::split(&sizes, per);
    let page = spot.page.min(all.len().saturating_sub(1));
    (all, page)
}

/// The rows or features in range `on`: the section's rows, About's, the features on their sub-page, and none on the
/// other sub-pages, which draw their own parts.
fn shown(
    cx: &Cx<'_>,
    sub: Option<&Opened>,
    placed: &[Placed<'_>],
    features: &[Feature],
    on: Range<usize>,
) -> (Vec<RowView>, Vec<FeatureRow>) {
    match sub.map(|o| o.sub) {
        Some(SubPage::Features) => {
            let shown = features.get(on).unwrap_or_default();
            let refused = |f: &Feature| features::refusal(cx.switched, f.id);
            let row = |f: &Feature| {
                let among = Among {
                    all: features,
                    t: cx.t,
                    icons: &cx.themes.icons.settings,
                    starting: features::starting(cx.starting, f.id),
                };
                features::row(f, refused(f), &among)
            };
            (Vec::new(), shown.iter().map(row).collect())
        }
        Some(SubPage::About) => (about::shown(cx, placed, &on), Vec::new()),
        Some(_) => (Vec::new(), Vec::new()),
        None => {
            let shown = placed.get(on).unwrap_or_default();
            (
                shown.iter().map(|p| rows::row(cx, *p)).collect(),
                Vec::new(),
            )
        }
    }
}

/// The open sub-page `o` of `section` with its crumb.
fn opened(t: &I18n, section: Section, o: &Opened) -> SubView {
    let (id, name) = (o.sub, crumb(t, section, o));
    SubView { id, name }
}

/// The crumb of the open sub-page `o` in `section`: its Add view's name, else its opening row's.
fn crumb(t: &I18n, section: Section, o: &Opened) -> String {
    match (o.sub, o.add) {
        (SubPage::Apps, true) => t.text(SET_APPS_OPEN),
        (SubPage::Endings, true) => t.text(SET_ENDING_NEW),
        _ => t.set_name(section, &o.key),
    }
}

/// The 13 rail buttons, `on` lit.
fn rail(cx: &Cx<'_>, on: Section) -> Vec<RailItem> {
    let item = |id: Section| RailItem {
        id,
        icon: spelled(id),
        name: cx.t.set_section(id),
        on: id == on,
    };
    Section::ALL.into_iter().map(item).collect()
}

/// The page's and the header's buttons' names.
fn names(cx: &Cx<'_>) -> Names {
    let t = cx.t;
    Names {
        advanced: t.text(SET_ADVANCED),
        back: t.text(SET_BACK),
        previous: t.text(PAGE_BACK),
        next: t.text(PAGE_ON),
        retry: t.text(RETRY),
        remove: t.text(SET_REMOVE),
        head: head(t),
    }
}

/// The header's buttons' names in `t`'s language.
pub(super) fn head(t: &I18n) -> Head {
    Head {
        minimise: t.text(SET_MINIMISE),
        close: t.text(SET_CLOSE),
        grip: t.text(SET_GRIP),
    }
}
