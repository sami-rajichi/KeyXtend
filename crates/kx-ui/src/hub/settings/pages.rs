//! Where the window stands, and the rows a section's page holds: every owner's rows merged by section and order, main
//! or Advanced, paged by the slots of `[ui] page_rows` they take.

use super::grown::{self, Grown};
use kx_module_api::ModuleId;
use kx_module_api::page::{Page, Row, Section, Style, SubPage};
use kx_module_api::ports::{OwnerSection, SectionState};
use std::ops::Range;

/// Where the window stands: a section, its main or Advanced page, the page shown, and an open sub-page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    /// The section lit on the rail.
    pub section: Section,
    /// Its Advanced page shows.
    pub advanced: bool,
    /// The page shown, from 0.
    pub page: usize,
    /// The sub-page open over it.
    pub sub: Option<Opened>,
}

impl Default for Spot {
    fn default() -> Self {
        Self {
            section: Section::ALL[0],
            advanced: false,
            page: 0,
            sub: None,
        }
    }
}

/// An open sub-page and the row that opened it, which names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Opened {
    /// The sub-page.
    pub sub: SubPage,
    /// The opening row's owner.
    pub owner: ModuleId,
    /// The opening row's key.
    pub key: String,
    /// The page that holds the opening row, which Back shows again.
    pub from: usize,
    /// Its Add view shows: the apps open now, or the typed line; Back goes to the list.
    pub add: bool,
}

/// One row with the owner section and page it comes from.
#[derive(Copy, Clone)]
pub(super) struct Placed<'a> {
    /// The owner's section.
    pub owner: &'a OwnerSection,
    /// The owner's page.
    pub page: &'a Page,
    /// The row.
    pub row: &'a Row,
}

/// The rows of the page at `spot`: those of its open sub-page when it holds rows, else those of its section's main or
/// Advanced page, as under a sub-page that draws its own parts.
#[must_use]
pub(super) fn at<'a>(owners: &'a [OwnerSection], spot: &Spot) -> Vec<Placed<'a>> {
    let sub = spot.sub.as_ref().map(|o| o.sub).filter(|s| s.holds_rows());
    if sub.is_some() {
        return by_order(owners, |row| row.sub == sub);
    }
    rows(owners, spot.section, spot.advanced)
}

/// The rows of `section`'s main or `advanced` page.
#[must_use]
pub(super) fn rows(owners: &[OwnerSection], section: Section, advanced: bool) -> Vec<Placed<'_>> {
    let on = |row: &Row| row.sub.is_none() && row.advanced == advanced;
    by_order(owners, |row| row.section == section && on(row))
}

/// Every owner's rows that `on` takes, by order; rows of equal order keep the owners' order.
fn by_order(owners: &[OwnerSection], on: impl Fn(&Row) -> bool) -> Vec<Placed<'_>> {
    let mut found: Vec<Placed<'_>> = owners
        .iter()
        .filter_map(|owner| owner.page.as_deref().map(|page| (owner, page)))
        .flat_map(|(owner, page)| page.rows.iter().map(move |row| Placed { owner, page, row }))
        .filter(|p| on(p.row))
        .collect();
    found.sort_by_key(|p| p.row.order);
    found
}

/// The row keyed `key` of `owner`, by the owner's id as QML sends it.
#[must_use]
pub(super) fn find<'a>(owners: &'a [OwnerSection], owner: &str, key: &str) -> Option<Placed<'a>> {
    let section = owners.iter().find(|o| o.owner.as_str() == owner)?;
    let page = section.page.as_deref()?;
    let row = page.rows.iter().find(|r| r.key == key)?;
    Some(Placed {
        owner: section,
        page,
        row,
    })
}

/// True when a newer version saved `owner`'s section, which then shows read-only (plan edge 4).
#[must_use]
pub(super) fn newer(owners: &[OwnerSection], owner: ModuleId) -> bool {
    owners
        .iter()
        .any(|o| o.owner == owner && o.state == SectionState::Newer)
}

/// True when `section` has rows on an Advanced page.
#[must_use]
pub(super) fn has_advanced(owners: &[OwnerSection], section: Section) -> bool {
    !rows(owners, section, true).is_empty()
}

/// How rows fill a page: `per` slots, `[ui] page_rows`, a choice drawn as cards or keys taking `span` more for them,
/// the cards' `[settings.cards] span` the window draws them with, and a row as many as its words need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Room<'a> {
    /// The slots a page holds.
    pub per: usize,
    /// The slots a choice's cards take.
    pub span: usize,
    /// The tiles an Arrange page holds.
    pub tiles: usize,
    /// The slots a row's note takes, its band's.
    pub note: usize,
    /// The languages a Translate into page holds.
    pub langs: usize,
    /// The rows that need more slots than their own.
    pub grown: &'a [Grown],
}

impl Room<'_> {
    /// The slots `placed` takes: its head's, if it has one, and its cards', or what its words need, a page at most.
    #[must_use]
    pub fn slots(self, placed: &Placed<'_>) -> usize {
        let row = placed.row;
        let own = usize::from(headed(row)) + if carded(row) { self.span } else { 0 };
        grown::find(self.grown, placed).map_or(own, |g| own.max(g.slots.min(self.per)))
    }

    /// True when the control of `placed` goes under its words.
    #[must_use]
    pub fn under(self, placed: &Placed<'_>) -> bool {
        grown::find(self.grown, placed).is_some_and(|g| g.under)
    }

    /// The slots `placed` fills a page with: its own, and its note's when it is `noted`.
    #[must_use]
    pub fn filled(self, placed: &Placed<'_>, noted: bool) -> usize {
        self.slots(placed) + if noted { self.note } else { 0 }
    }
}

/// True when `row`'s choices draw as cards or keys.
#[must_use]
pub(super) const fn carded(row: &Row) -> bool {
    matches!(row.style, Some(Style::Cards | Style::Keys))
}

/// True when `row` shows its label and hint on a card of its own: all but the theme cards, which their group names
/// (mock-up lookView).
#[must_use]
pub(super) const fn headed(row: &Row) -> bool {
    !matches!(row.style, Some(Style::Cards))
}

/// The pages items of `sizes` slots fill at `per` a page, each as the range of its items: an item that would pass
/// `per` starts the next page, and one larger than a page fills one alone. At least one page, so an empty one shows.
#[must_use]
pub(super) fn split(sizes: &[usize], per: usize) -> Vec<Range<usize>> {
    let mut pages = Vec::new();
    let (mut start, mut used) = (0, 0);
    for (at, &size) in sizes.iter().enumerate() {
        if used > 0 && used + size > per {
            pages.push(start..at);
            (start, used) = (at, 0);
        }
        used += size;
    }
    pages.push(start..sizes.len());
    pages
}

/// The row of `page` that `row`'s `tie` names, if any.
#[must_use]
pub(super) fn tie_of<'a>(page: &'a Page, row: &Row) -> Option<&'a Row> {
    let key = row.tie.as_deref()?;
    page.rows.iter().find(|r| r.key == key)
}
