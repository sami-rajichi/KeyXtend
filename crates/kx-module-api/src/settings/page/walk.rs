//! A row's moves: minus and plus, a switch's or toggle's flip, a chip's tick, the ends and Custom. Each new value is
//! offered to `accept`, the owner's own check, so a refused step is skipped or dims its button.

use super::{Choices, Control, Ends, Row, Walk};
use toml::{Table, Value};

impl Row {
    /// The value minus (or plus when `up`) writes: the next step or choice `accept` takes; `None` at an end, for a key
    /// `values` lacks, or for a row that does not step.
    #[must_use]
    pub fn moved(
        &self,
        values: &Table,
        up: bool,
        accept: impl Fn(&Value) -> bool,
    ) -> Option<Value> {
        let now = values.get(&self.key)?;
        match &self.control {
            Control::Number { walk, .. } => match walk {
                Walk::Steps(steps) => stepped(steps, now, up, accept),
                Walk::Step(step) => by(now, step, up).filter(|v| accept(v)),
                Walk::StepKey(key) => by(now, values.get(key)?, up).filter(|v| accept(v)),
            },
            Control::Choice(Choices::Listed(choices)) => chosen(choices, now, up, accept),
            _ => None,
        }
    }

    /// True when this switch reads as on: its flag is set, or its word is the one for on.
    #[must_use]
    pub fn is_on(&self, values: &Table) -> bool {
        let now = values.get(&self.key);
        match &self.control {
            Control::Switch => now == Some(&Value::Boolean(true)),
            Control::Worded { on, .. } => now.and_then(Value::as_str) == Some(on),
            _ => false,
        }
    }

    /// The value a flip of this switch writes; `None` for another kind, a value that is no flag or word, or a refusal.
    #[must_use]
    pub fn flipped(&self, values: &Table, accept: impl Fn(&Value) -> bool) -> Option<Value> {
        match &self.control {
            Control::Switch => flip(values.get(&self.key)?, accept),
            Control::Worded { off, on } => {
                values.get(&self.key)?.as_str()?;
                let next = if self.is_on(values) { off } else { on };
                Some(Value::from(next.as_str())).filter(|v| accept(v))
            }
            _ => None,
        }
    }

    /// The flag a click on toggle `key` writes to that key, which `accept` checks; `None` for another kind, a key the
    /// row lacks, a value that is not a flag, or a refusal.
    #[must_use]
    pub fn toggled(
        &self,
        values: &Table,
        key: &str,
        accept: impl Fn(&Value) -> bool,
    ) -> Option<Value> {
        match &self.control {
            Control::Toggles(keys) if keys.iter().any(|k| k == key) => {
                flip(values.get(key)?, accept)
            }
            _ => None,
        }
    }

    /// The list a tick of `chip` writes: the ticked chips in the order of `choices`, `chip` in or out, so a Custom
    /// item goes; `None` for another kind, a chip not offered, a value that is not a list, or a refusal.
    #[must_use]
    pub fn ticked(
        &self,
        values: &Table,
        chip: &Value,
        accept: impl Fn(&Value) -> bool,
    ) -> Option<Value> {
        let Control::Chips { choices, .. } = &self.control else {
            return None;
        };
        let Value::Array(now) = values.get(&self.key)? else {
            return None;
        };
        if !choices.contains(chip) {
            return None;
        }
        let ticked = |c: &&Value| now.contains(c) != (*c == chip);
        let next = choices.iter().filter(ticked).cloned().collect();
        Some(Value::Array(next)).filter(|v| accept(v))
    }

    /// Where the value stands: an end is where minus or plus finds nothing `accept` takes.
    #[must_use]
    pub fn ends(&self, values: &Table, accept: impl Fn(&Value) -> bool) -> Ends {
        Ends {
            low: self.moved(values, false, &accept).is_none(),
            high: self.moved(values, true, &accept).is_none(),
        }
    }

    /// True when `value` is one no choice matches, or a chip list holding one no chip matches; it shows as Custom and
    /// is kept, a chip list only until the next tick.
    #[must_use]
    pub fn is_custom(&self, value: &Value) -> bool {
        match &self.control {
            Control::Choice(Choices::Listed(choices)) => !choices.contains(value),
            Control::Chips { choices, .. } => {
                !matches!(value, Value::Array(items) if items.iter().all(|i| choices.contains(i)))
            }
            _ => false,
        }
    }
}

/// The first step beyond `now` that `accept` takes, nearest first.
fn stepped(
    steps: &[Value],
    now: &Value,
    up: bool,
    accept: impl Fn(&Value) -> bool,
) -> Option<Value> {
    let at = number(now)?;
    let fits =
        |s: &&Value| number(s).is_some_and(|x| if up { x > at } else { x < at }) && accept(s);
    let found = if up {
        steps.iter().find(fits)
    } else {
        steps.iter().rev().find(fits)
    };
    found.cloned()
}

/// The first choice past `now` that `accept` takes; a Custom value sits before the first choice.
fn chosen(
    choices: &[Value],
    now: &Value,
    up: bool,
    accept: impl Fn(&Value) -> bool,
) -> Option<Value> {
    let at = choices.iter().position(|c| c == now);
    let found = match (at, up) {
        (Some(at), true) => choices.iter().skip(at + 1).find(|c| accept(c)),
        (Some(at), false) => choices.iter().take(at).rev().find(|c| accept(c)),
        (None, true) => choices.iter().find(|c| accept(c)),
        (None, false) => None,
    };
    found.cloned()
}

/// `now` moved by `step`: whole numbers stay whole, and a float lands on the finer of the two values' decimals.
fn by(now: &Value, step: &Value, up: bool) -> Option<Value> {
    if let (Value::Integer(n), Value::Integer(s)) = (now, step) {
        let next = if up {
            n.checked_add(*s)
        } else {
            n.checked_sub(*s)
        };
        return next.map(Value::Integer);
    }
    let (n, s) = (number(now)?, number(step)?);
    let next = if up { n + s } else { n - s };
    let scale = 10_f64.powi(decimals(n).max(decimals(s)));
    let landed = if scale.is_finite() {
        (next * scale).round() / scale
    } else {
        next
    };
    Some(Value::Float(landed))
}

/// How many decimals `x` shows in its shortest form.
fn decimals(x: f64) -> i32 {
    let text = x.to_string();
    let after = text.split_once('.').map_or(0, |(_, d)| d.len());
    i32::try_from(after).unwrap_or(i32::MAX)
}

/// A number to step and order by: an integer within `i32`, or a float.
pub(super) fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Integer(i) => i32::try_from(*i).ok().map(f64::from),
        Value::Float(f) => Some(*f),
        _ => None,
    }
}

/// The other flag, when `now` is one that `accept` takes flipped.
fn flip(now: &Value, accept: impl Fn(&Value) -> bool) -> Option<Value> {
    let Value::Boolean(on) = now else {
        return None;
    };
    Some(Value::Boolean(!on)).filter(|v| accept(v))
}
