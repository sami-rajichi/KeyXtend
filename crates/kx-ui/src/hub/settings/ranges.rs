//! A number row's real reach (edge 1): the lowest and highest value minus and plus get to through the owner's check,
//! with a tied row moved to each of its own ends first; which dimmed end the tie explains; and values read as their
//! default's type, so a hand-written `size = 1` steps as `1.0` does.

use kx_module_api::page::{Ends, Row};
use toml::{Table, Value};

/// The most steps one walk takes; a row whose check sets no limit shows no range.
const MOST_STEPS: usize = 1_000;

/// Checks a set of changes laid over the owner's values, as the settings file would.
pub(super) type Check<'a> = dyn Fn(&Table) -> bool + 'a;

/// The lowest and highest value a row really reaches.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Reach {
    /// The lowest.
    pub low: Value,
    /// The highest.
    pub high: Value,
}

/// `values` with each whole number whose default is a float read as that float.
#[must_use]
pub(super) fn typed(values: &Table, defaults: &Table) -> Table {
    let read = |(key, value): (&String, &Value)| {
        let float = matches!(defaults.get(key), Some(Value::Float(_)));
        let value = match value {
            Value::Integer(i) if float => {
                i32::try_from(*i).map_or(value.clone(), |i| Value::Float(f64::from(i)))
            }
            _ => value.clone(),
        };
        (key.clone(), value)
    };
    values.iter().map(read).collect()
}

/// `row`'s reach from `values`; a `tie` row is first moved to each of its own ends, so the reach counts both rows.
/// `None` when `values` lacks either row's key.
#[must_use]
pub(super) fn reach(
    row: &Row,
    tie: Option<&Row>,
    values: &Table,
    check: &Check<'_>,
) -> Option<Reach> {
    let none = Table::new();
    let Some(tie) = tie else {
        let low = walk(row, values, &none, false, check)?;
        let high = walk(row, values, &none, true, check)?;
        return Some(Reach { low, high });
    };
    let ends = [false, true].map(|up| walk(tie, values, &none, up, check));
    let moved = |t: &Value, up: bool| {
        let set = Table::from_iter([(tie.key.clone(), t.clone())]);
        let mut at = values.clone();
        at.extend(set.clone());
        walk(row, &at, &set, up, check)
    };
    let mut lows = Vec::new();
    let mut highs = Vec::new();
    for t in ends.iter().flatten() {
        lows.push(moved(t, false)?);
        highs.push(moved(t, true)?);
    }
    let low = lows
        .into_iter()
        .reduce(|a, b| if below(&b, &a) { b } else { a })?;
    let high = highs
        .into_iter()
        .reduce(|a, b| if below(&a, &b) { b } else { a })?;
    Some(Reach { low, high })
}

/// Which dimmed end of a row at `now` its tie explains: plus (`true`) dims below its reach, or minus (`false`) above
/// it; `None` when each dimmed end is the row's own.
#[must_use]
pub(super) fn tied(ends: Ends, now: &Value, reach: &Reach) -> Option<bool> {
    if ends.high && below(now, &reach.high) {
        Some(true)
    } else if ends.low && below(&reach.low, now) {
        Some(false)
    } else {
        None
    }
}

/// The furthest value `row` gets to from `values`, down or `up`, each step checked with `set` and itself as changes;
/// `None` when `values` lacks its key or the walk could still go on after `MOST_STEPS`.
fn walk(row: &Row, values: &Table, set: &Table, up: bool, check: &Check<'_>) -> Option<Value> {
    let mut at = values.clone();
    let fits = |v: &Value| {
        let mut changes = set.clone();
        changes.insert(row.key.clone(), v.clone());
        check(&changes)
    };
    for _ in 0..MOST_STEPS {
        let Some(next) = row.moved(&at, up, fits) else {
            return at.get(&row.key).cloned();
        };
        at.insert(row.key.clone(), next);
    }
    let ended = row.moved(&at, up, fits).is_none();
    ended.then(|| at.get(&row.key).cloned()).flatten()
}

/// Which side of its tie a refused `wanted` value crossed from `now`: below (`true`) when it rose to the tie's value or
/// past it, above (`false`) when it fell to it or past it; `None` when it stayed on its side.
#[must_use]
pub(super) fn crossed(now: &Value, wanted: &Value, tie: &Value) -> Option<bool> {
    if below(now, tie) && !below(wanted, tie) {
        Some(true)
    } else if below(tie, now) && !below(tie, wanted) {
        Some(false)
    } else {
        None
    }
}

/// True when number `a` is below number `b`; a value that is not a number is below none.
pub(super) fn below(a: &Value, b: &Value) -> bool {
    number(a).zip(number(b)).is_some_and(|(a, b)| a < b)
}

/// A number to compare: an integer within `i32`, or a float.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Integer(i) => i32::try_from(*i).ok().map(f64::from),
        Value::Float(f) => Some(*f),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
