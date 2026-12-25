//! An owner's Settings page as its `page_rows` test reads it: the page parses and fits the owner's defaults, the owner's
//! check takes every listed choice and chip, its keys sit on the pages expected, and each number row's steps reach both
//! ends of its range through that check.

use kx_module_api::page::{Choices, Control, Page, Row, Section, SubPage};
use kx_module_api::{SettingsError, SettingsSpec};
use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use toml::{Table, Value};

/// The most moves one walk takes before it counts as stuck.
const MAX_MOVES: usize = 100_000;

/// A number a settings type holds, at any width.
pub trait Num: Copy {
    /// The number as the settings file writes it.
    fn value(self) -> Value;
}

/// Widths that always fit the file's integers.
macro_rules! narrow {
    ($($t:ty),*) => {$(
        impl Num for $t {
            fn value(self) -> Value {
                Value::Integer(i64::from(self))
            }
        }
    )*};
}

/// Widths whose top may not fit, which saturate.
macro_rules! wide {
    ($($t:ty),*) => {$(
        impl Num for $t {
            fn value(self) -> Value {
                Value::Integer(i64::try_from(self).unwrap_or(i64::MAX))
            }
        }
    )*};
}

narrow!(u8, u16, u32, i32, i64);
wide!(u64, usize);

impl Num for f64 {
    fn value(self) -> Value {
        Value::Float(self)
    }
}

/// The keys a page shows, section by section in rail order, each section's keys in row order.
pub type Pages<'a> = Vec<(Section, Vec<&'a str>)>;

/// One section's expected keys, in row order, as a test writes them.
pub type Expected<'a> = (Section, &'a [&'a str]);

/// A number row's walk: the ends its owner's check allows, from the defaults and any values set first.
#[derive(Debug)]
pub struct Reach {
    key: &'static str,
    low: Value,
    high: Value,
    with: Table,
}

/// A walk of `key` from the defaults to both ends of `range`.
#[must_use]
pub fn reach<T: Num>(key: &'static str, range: &RangeInclusive<T>) -> Reach {
    reach_ends(key, *range.start(), *range.end())
}

/// A walk of `key` from the defaults to `low` and `high`.
#[must_use]
pub fn reach_ends<T: Num>(key: &'static str, low: T, high: T) -> Reach {
    let (low, high, with) = (low.value(), high.value(), Table::new());
    Reach {
        key,
        low,
        high,
        with,
    }
}

impl Reach {
    /// The same walk with setting `key` at `value` first, as a tied row's partner.
    #[must_use]
    pub fn with(mut self, key: &str, value: impl Num) -> Self {
        self.with.insert(key.to_owned(), value.value());
        self
    }
}

/// One owner's page, read and checked against its defaults and its check.
pub struct OwnerPage {
    page: Page,
    defaults: Table,
    validate: fn(&Table) -> Result<(), SettingsError>,
}

impl OwnerPage {
    /// Reads `spec`'s page, checks it against the defaults, and asserts the owner's check takes every listed choice,
    /// both words of a switch and every chip alone.
    ///
    /// # Panics
    /// With the reason, when the owner has no page or one of those fails.
    #[must_use]
    pub fn of(spec: &SettingsSpec) -> Self {
        let defaults: Table = match spec.defaults.parse() {
            Ok(table) => table,
            Err(e) => panic!("the defaults do not parse: {e}"),
        };
        let page = match spec.page() {
            Ok(Some(page)) => page,
            other => panic!("no page: {other:?}"),
        };
        if let Err(e) = page.check(&defaults) {
            panic!("the page does not fit its owner: {e}");
        }
        let owner = Self {
            page,
            defaults,
            validate: spec.validate,
        };
        owner.assert_choices();
        owner
    }

    /// The row keyed `key`.
    ///
    /// # Panics
    /// When there is none.
    #[must_use]
    pub fn row(&self, key: &str) -> &Row {
        match self.page.rows.iter().find(|r| r.key == key) {
            Some(row) => row,
            None => panic!("no row {key}"),
        }
    }

    /// The keys the main pages show, or the Advanced pages when `advanced`: each section with rows, in rail order, with
    /// its keys in row order; a toggles row's flags follow its key.
    #[must_use]
    pub fn keys(&self, advanced: bool) -> Pages<'_> {
        let mut rows: Vec<&Row> = (self.page.rows.iter())
            .filter(|r| r.advanced == advanced && r.sub.is_none())
            .collect();
        rows.sort_by_key(|r| (rail(r.section), r.order));
        let mut pages: Pages<'_> = Vec::new();
        for row in rows {
            match pages.last_mut() {
                Some((section, keys)) if *section == row.section => keys.extend(shown(row)),
                _ => pages.push((row.section, shown(row).collect())),
            }
        }
        pages
    }

    /// The keys sub-page `sub` shows, in row order, which `assert_keys` counts as shown.
    #[must_use]
    pub fn sub_keys(&self, sub: SubPage) -> Vec<&str> {
        let on = |r: &&Row| r.sub == Some(sub);
        let mut rows: Vec<&Row> = self.page.rows.iter().filter(on).collect();
        rows.sort_by_key(|r| r.order);
        rows.into_iter().flat_map(shown).collect()
    }

    /// Asserts the main and Advanced pages show exactly `main` and `advanced`, section by section and in that order, no
    /// two rows of a place share an order, nothing shows an `absent` key, and every setting is shown or `absent`, so
    /// a new one needs a decision.
    ///
    /// # Panics
    /// When one of those does not hold.
    pub fn assert_keys(&self, main: &[Expected<'_>], advanced: &[Expected<'_>], absent: &[&str]) {
        let (on_main, on_advanced) = (self.keys(false), self.keys(true));
        assert_eq!(on_main, owned(main), "the main pages");
        assert_eq!(on_advanced, owned(advanced), "the Advanced pages");
        let places: BTreeSet<(usize, Option<usize>, u16)> = (self.page.rows.iter())
            .map(|r| (rail(r.section), r.sub.map(sub_place), r.order))
            .collect();
        assert_eq!(places.len(), self.page.rows.len(), "two rows share a place");
        let on_subs = SubPage::ALL.into_iter().flat_map(|s| self.sub_keys(s));
        let shown: BTreeSet<&str> = (on_main.into_iter().chain(on_advanced))
            .flat_map(|(_, keys)| keys)
            .chain(on_subs)
            .collect();
        let leaked: Vec<&&str> = absent.iter().filter(|k| shown.contains(**k)).collect();
        assert!(leaked.is_empty(), "absent keys shown: {leaked:?}");
        let known = |k: &&String| shown.contains(k.as_str()) || absent.contains(&k.as_str());
        let loose: Vec<&String> = self.defaults.keys().filter(|k| !known(k)).collect();
        assert!(
            loose.is_empty(),
            "settings neither shown nor absent: {loose:?}"
        );
    }

    /// Asserts `reaches` walks every number row once, and each walk stops at its two ends.
    ///
    /// # Panics
    /// When a number row is walked twice or not at all, a walk stops elsewhere, or one never stops.
    pub fn assert_reach(&self, reaches: &[Reach]) {
        let number = |r: &&Row| matches!(r.control, Control::Number { .. });
        let numbers: BTreeSet<&str> = (self.page.rows.iter().filter(number))
            .map(|r| r.key.as_str())
            .collect();
        let walked: Vec<&str> = reaches.iter().map(|r| r.key).collect();
        assert_eq!(set(&walked), numbers, "the number rows walked");
        assert_eq!(walked.len(), numbers.len(), "a number row walked twice");
        for reach in reaches {
            let row = self.row(reach.key);
            let mut values = self.defaults.clone();
            values.extend(reach.with.clone());
            let ends = (self.end(row, &values, false), self.end(row, &values, true));
            assert_eq!(
                ends,
                (reach.low.clone(), reach.high.clone()),
                "{}",
                reach.key
            );
        }
    }

    /// Where `row` stops when minus (plus when `up`) is clicked from `values` until it dims.
    fn end(&self, row: &Row, values: &Table, up: bool) -> Value {
        let mut values = values.clone();
        for _ in 0..MAX_MOVES {
            let accept = |v: &Value| self.takes(&values, &row.key, v);
            let Some(next) = row.moved(&values, up, accept) else {
                match values.remove(&row.key) {
                    Some(end) => return end,
                    None => panic!("{} has no value", row.key),
                }
            };
            values.insert(row.key.clone(), next);
        }
        panic!("{} never stops", row.key);
    }

    /// True when the owner's check takes `values` with setting `key` at `value`.
    fn takes(&self, values: &Table, key: &str, value: &Value) -> bool {
        let mut next = values.clone();
        next.insert(key.to_owned(), value.clone());
        (self.validate)(&next).is_ok()
    }

    /// Asserts the owner's check takes each listed choice, and each chip as a list of its own, over the defaults.
    fn assert_choices(&self) {
        for row in &self.page.rows {
            let tried: Vec<Value> = match &row.control {
                Control::Choice(Choices::Listed(choices)) => choices.clone(),
                Control::Chips { choices, .. } => choices
                    .iter()
                    .map(|c| Value::Array(vec![c.clone()]))
                    .collect(),
                Control::Worded { off, on } => [off, on].map(|w| Value::String(w.clone())).to_vec(),
                _ => continue,
            };
            for value in tried {
                let taken = self.takes(&self.defaults, &row.key, &value);
                assert!(taken, "{} refuses its choice {value}", row.key);
            }
        }
    }
}

/// The keys `row` shows: its own, and a toggles row's flags.
fn shown(row: &Row) -> impl Iterator<Item = &str> {
    let flags = match &row.control {
        Control::Toggles(keys) => keys.as_slice(),
        _ => &[],
    };
    std::iter::once(row.key.as_str()).chain(flags.iter().map(String::as_str))
}

/// `keys` as a set.
fn set<'a>(keys: &[&'a str]) -> BTreeSet<&'a str> {
    keys.iter().copied().collect()
}

/// `expected` in the shape `OwnerPage::keys` gives.
fn owned<'a>(expected: &[Expected<'a>]) -> Pages<'a> {
    let own = |(section, keys): &Expected<'a>| (*section, keys.to_vec());
    expected.iter().map(own).collect()
}

/// Where `section` sits on the rail.
fn rail(section: Section) -> usize {
    place(&Section::ALL, section)
}

/// Where `sub` sits among the sub-pages.
fn sub_place(sub: SubPage) -> usize {
    place(&SubPage::ALL, sub)
}

/// Where `one` sits in `all`.
fn place<T: Copy + PartialEq>(all: &[T], one: T) -> usize {
    (all.iter().position(|o| *o == one)).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests;
