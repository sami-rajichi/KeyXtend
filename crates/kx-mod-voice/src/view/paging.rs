//! The panel's paging: a list `page_rows` to a page, a group that fits a page never split, and the page holding the
//! held row shown, noting what each shown row stands for.

use std::mem;

use kx_module_api::ports::Pages;

use super::short;
use crate::panel::{Key, Panel};

impl Panel {
    /// The shown page of `list`, `page_rows` to a page, kept within it; notes what each shown row stands for.
    pub(crate) fn paged<T>(&mut self, list: Vec<(Key, T)>) -> (Vec<T>, Pages) {
        self.grouped(list.into_iter().map(|row| vec![row]).collect())
    }

    /// As `paged`, but a group that fits a page never splits: it starts the next page instead. The page holding the
    /// held row shows, so a click that moves its row keeps it on screen.
    pub(crate) fn grouped<T>(&mut self, groups: Vec<Vec<(Key, T)>>) -> (Vec<T>, Pages) {
        let mut pages = lay_out(groups, self.rows.max(1));
        let holds = |p: &Vec<(Key, T)>| p.iter().any(|(k, _)| self.hold.as_ref() == Some(k));
        let held = pages.iter().position(holds);
        let count = pages.len().max(1);
        let at = held.unwrap_or(self.at).min(count - 1);
        self.at = at;
        let page = pages.get_mut(at).map(mem::take).unwrap_or_default();
        let (keys, rows): (Vec<Key>, Vec<T>) = page.into_iter().unzip();
        self.shown = keys;
        let pages = Pages {
            at: short(at),
            count: short(count),
        };
        (rows, pages)
    }

    /// One page and no rows, as the set text, a card and a key page.
    pub(crate) fn single(&mut self) -> Pages {
        self.shown.clear();
        Pages { at: 0, count: 1 }
    }
}

/// `groups` laid out `per` rows to a page: a group that fits a page but not what is left of this one starts the next.
fn lay_out<T>(groups: Vec<Vec<(Key, T)>>, per: usize) -> Vec<Vec<(Key, T)>> {
    let mut pages: Vec<Vec<(Key, T)>> = Vec::new();
    for group in groups {
        let left = pages.last().map_or(0, |p| per - p.len());
        if group.len() > left && group.len() <= per {
            pages.push(Vec::new());
        }
        for row in group {
            match pages.last_mut() {
                Some(page) if page.len() < per => page.push(row),
                _ => pages.push(vec![row]),
            }
        }
    }
    pages
}
