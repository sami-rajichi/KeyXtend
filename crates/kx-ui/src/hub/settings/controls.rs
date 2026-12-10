//! A row's control as QML reads it: a value in its unit with its muted range, the ends that dim minus and plus with the
//! tie's note, and the choices, chips or flags with the one picked, each by its id and name, a card with its line. A
//! value no choice matches shows as Custom and is kept (edge 3).

use super::pages::carded;
use super::ranges::{Check, reach, tied};
use crate::I18n;
use crate::i18n::keys::{
    SET_ABOVE, SET_BELOW, SET_CUSTOM, SET_MINUS, SET_NEXT, SET_OFF, SET_ON, SET_PLUS, SET_PREVIOUS,
    THEME,
};
use kx_module_api::Offer;
use kx_module_api::page::{ChoiceSource, Choices, Control, Ends, Row, Unit};
use serde::Serialize;
use toml::{Table, Value};

/// What a row's control is built from.
pub(super) struct Parts<'a> {
    pub t: &'a I18n,
    /// The row, its sourced choices listed.
    pub row: &'a Row,
    /// Where its choices come from, if from a source.
    pub source: Option<ChoiceSource>,
    /// What its owner offers that source, each value with its own name.
    pub offers: &'a [Offer],
    /// The row its `tie` names, if that is a row of the page; the tie's note names it.
    pub tie: Option<&'a Row>,
    /// The owner's values as shown.
    pub values: &'a Table,
    /// The owner's check of a set of changes.
    pub check: &'a Check<'a>,
    /// The row's name.
    pub label: &'a str,
}

/// A control's parts; each kind fills its own.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Shown {
    value: String,
    on: bool,
    custom: bool,
    range: Option<String>,
    steps: Option<Steps>,
    choices: Vec<Choice>,
}

/// A stepper's or a choice's ends, their names for readers, and the note a dimmed end the tie explains shows.
#[derive(Serialize)]
struct Steps {
    low: bool,
    high: bool,
    minus: String,
    plus: String,
    tie: Option<String>,
}

/// A choice, a chip or a flag: its id, its name, whether it is the one picked or ticked, and a card's line under its
/// name, which only a choice drawn as cards or keys has.
#[derive(Serialize)]
struct Choice {
    id: String,
    label: String,
    on: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<String>,
}

/// The parts of `p`'s control.
#[must_use]
pub(super) fn shown(p: &Parts<'_>) -> Shown {
    match &p.row.control {
        Control::Switch => {
            let on = p.values.get(&p.row.key) == Some(&Value::Boolean(true));
            let value = p.t.text(if on { SET_ON } else { SET_OFF });
            Shown {
                value,
                on,
                ..Shown::default()
            }
        }
        Control::Number { unit, never, .. } => number(p, *unit, *never),
        Control::Choice(Choices::Listed(list)) => choice(p, list),
        Control::Chips { choices, unit } => chips(p, choices, *unit),
        Control::Toggles(keys) => Shown {
            choices: keys.iter().map(|k| flag(p, k)).collect(),
            ..Shown::default()
        },
        _ => Shown::default(),
    }
}

/// A number's value, range, ends and the tie's note; with no value, only both ends dimmed, still named.
fn number(p: &Parts<'_>, unit: Unit, never: bool) -> Shown {
    let (t, row, ends) = (p.t, p.row, ends(p));
    let Some(now) = p.values.get(&row.key) else {
        let steps = Some(steps(p, ends, SET_MINUS, SET_PLUS, None));
        return Shown {
            steps,
            ..Shown::default()
        };
    };
    let reach = reach(row, p.tie, p.values, p.check);
    let tie = p.tie.zip(reach.as_ref()).and_then(|(tie, r)| {
        let key = if tied(ends, now, r)? {
            SET_BELOW
        } else {
            SET_ABOVE
        };
        Some(t.set_about(key, &t.set_name(tie.section, &tie.key)))
    });
    Shown {
        value: t.set_value(unit, now, never),
        range: reach.map(|r| t.set_range(unit, &r.low, &r.high, never)),
        steps: Some(steps(p, ends, SET_MINUS, SET_PLUS, tie)),
        ..Shown::default()
    }
}

/// A choice's value, Custom when none matches, its ends and every choice with the one picked.
fn choice(p: &Parts<'_>, list: &[Value]) -> Shown {
    let now = p.values.get(&p.row.key);
    let custom = now.is_some_and(|v| p.row.is_custom(v));
    let each = |(at, v): (usize, &Value)| picked(p, at, v, now == Some(v));
    let choices: Vec<Choice> = list.iter().enumerate().map(each).collect();
    let value = match choices.iter().find(|c| c.on) {
        Some(c) if !custom => c.label.clone(),
        _ => p.t.text(SET_CUSTOM),
    };
    Shown {
        value,
        custom,
        steps: Some(steps(p, ends(p), SET_PREVIOUS, SET_NEXT, None)),
        choices,
        ..Shown::default()
    }
}

/// Every chip with the ticked ones, a chip in `unit` named by its value; Custom while the list holds another item.
fn chips(p: &Parts<'_>, list: &[Value], unit: Option<Unit>) -> Shown {
    let now = p.values.get(&p.row.key);
    let ticked = |v: &Value| matches!(now, Some(Value::Array(items)) if items.contains(v));
    let chip = |(at, v): (usize, &Value)| match unit {
        Some(unit) => Choice {
            id: value_id(p.row, at, v),
            label: p.t.set_value(unit, v, false),
            on: ticked(v),
            line: None,
        },
        None => picked(p, at, v, ticked(v)),
    };
    Shown {
        custom: now.is_some_and(|v| p.row.is_custom(v)),
        choices: list.iter().enumerate().map(chip).collect(),
        ..Shown::default()
    }
}

/// Flag `key` of a toggles row, on when its switch is.
fn flag(p: &Parts<'_>, key: &str) -> Choice {
    Choice {
        id: key.to_owned(),
        label: p.t.set_choice(p.row.section, &p.row.key, key),
        on: p.values.get(key) == Some(&Value::Boolean(true)),
        line: None,
    }
}

/// Choice `value` at place `at` with its name: a theme's from the themes' names, an owner's offer by its own name, any
/// other from the row's own, which may quote the value; a card's line too.
fn picked(p: &Parts<'_>, at: usize, value: &Value, on: bool) -> Choice {
    let (id, row) = (value_id(p.row, at, value), p.row);
    let offer = p.offers.iter().find(|o| o.value == id);
    let label = match (p.source, offer) {
        (Some(ChoiceSource::Themes), _) => p.t.name_of(THEME, &id),
        (_, Some(offer)) => offer.name.clone(),
        _ => p.t.set_mark(row.section, &row.key, &id, &text_of(value)),
    };
    let line = carded(row).then(|| p.t.set_line(row.section, &row.key, &id));
    Choice {
        id,
        label,
        on,
        line: line.flatten(),
    }
}

/// Where minus and plus, or the chevrons, dim, each step checked alone over the waiting changes.
fn ends(p: &Parts<'_>) -> Ends {
    let key = &p.row.key;
    p.row.ends(p.values, |v| {
        (p.check)(&Table::from_iter([(key.clone(), v.clone())]))
    })
}

/// The ends with their names for readers, from `minus` and `plus`, and the tie's note.
fn steps(p: &Parts<'_>, ends: Ends, minus: &str, plus: &str, tie: Option<String>) -> Steps {
    Steps {
        low: ends.low,
        high: ends.high,
        minus: p.t.set_about(minus, p.label),
        plus: p.t.set_about(plus, p.label),
        tie,
    }
}

/// The id the value at place `at` of `row` names its text by: the page's name for it, else its own text.
#[must_use]
fn value_id(row: &Row, at: usize, value: &Value) -> String {
    row.names.get(at).cloned().unwrap_or_else(|| text_of(value))
}

/// A value as text: a word itself, a number its digits.
fn text_of(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
