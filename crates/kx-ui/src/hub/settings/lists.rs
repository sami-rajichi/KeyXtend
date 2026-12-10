//! A list setting's edits, as Apps that need real key presses and Email endings use them (edge 12): Remove drops one
//! item; Add refuses an item the list holds already, one the owner's check refuses on its own, and one past the list's
//! limit, each with its own reason; `limit` reads that limit. `accept` is the owner's check of the whole list.

use toml::Value;

/// Why Add refused an item.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The list holds it already, in any letter case.
    Listed,
    /// The owner's check refuses it even alone, as an ending that is not like name.com.
    Invalid,
    /// The list is at its limit, which is its length.
    Full,
}

/// `list` with `item` added at its end, unless `accept` refuses the new list; the refusal says why.
///
/// # Errors
/// `Refusal::Listed`, `Invalid` or `Full`.
pub fn add(
    list: &[String],
    item: &str,
    accept: impl Fn(&Value) -> bool,
) -> Result<Vec<String>, Refusal> {
    if list.iter().any(|i| i.eq_ignore_ascii_case(item)) {
        return Err(Refusal::Listed);
    }
    if !accept(&value(&[item.to_owned()])) {
        return Err(Refusal::Invalid);
    }
    let mut next = list.to_vec();
    next.push(item.to_owned());
    if accept(&value(&next)) {
        Ok(next)
    } else {
        Err(Refusal::Full)
    }
}

/// `list` without its item at `at`; `None` for no such item or when `accept` refuses the shorter list.
#[must_use]
pub fn remove(list: &[String], at: usize, accept: impl Fn(&Value) -> bool) -> Option<Vec<String>> {
    if at >= list.len() {
        return None;
    }
    let mut next = list.to_vec();
    next.remove(at);
    accept(&value(&next)).then_some(next)
}

/// The items read from a list setting's value; a value that is not a list of texts reads as empty.
#[must_use]
pub fn items(value: &Value) -> Vec<String> {
    let Value::Array(items) = value else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|i| i.as_str().map(str::to_owned))
        .collect()
}

/// `items` as the setting's value.
#[must_use]
pub fn value(items: &[String]) -> Value {
    Value::Array(items.iter().cloned().map(Value::String).collect())
}

/// The longest list `limit` asks the check about; a check that takes one this long shows no limit.
const PROBE_MOST: usize = 1 << 12;

/// What `limit` read from the owner's check.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Limit {
    /// It takes at most this many items.
    Most(usize),
    /// It took `PROBE_MOST` items, so it shows no limit.
    Unlimited,
    /// No item to probe with, or the check refuses the item alone.
    Unknown,
}

impl Limit {
    /// Whether a list of `n` items takes one more: below its limit, or with none read.
    #[must_use]
    pub const fn room(self, n: usize) -> bool {
        match self {
            Self::Most(most) => n < most,
            Self::Unlimited | Self::Unknown => true,
        }
    }

    /// The limit, or `n` with none read.
    #[must_use]
    pub const fn or(self, n: usize) -> usize {
        match self {
            Self::Most(most) => most,
            Self::Unlimited | Self::Unknown => n,
        }
    }
}

/// The most items `accept` takes, read through lists that repeat `item`, as the endings' count shows it (edge 12). The
/// probe relies on the check counting items: one that refused a repeated item would read as a limit of 1.
#[must_use]
pub fn limit(item: &str, accept: impl Fn(&Value) -> bool) -> Limit {
    let takes = |n: usize| accept(&value(&vec![item.to_owned(); n]));
    if !takes(1) {
        return Limit::Unknown;
    }
    let mut high = 2;
    while takes(high) {
        if high >= PROBE_MOST {
            return Limit::Unlimited;
        }
        high *= 2;
    }
    let mut low = high / 2;
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if takes(mid) {
            low = mid;
        } else {
            high = mid;
        }
    }
    Limit::Most(low)
}
