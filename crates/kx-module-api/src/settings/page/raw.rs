//! A row as the file writes it, then checked into a `Row`: each kind takes only its own fields and needs its own. A
//! field counts as given whenever the file writes it, even empty or false.

use super::{Action, ChoiceSource, Choices, Control, Row, Section, Style, SubPage, Unit, Walk};
use serde::{Deserialize, Serialize};
use toml::Value;

/// How a row changes its value, as the file names it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    /// On or off.
    Switch,
    /// A number with minus and plus.
    Number,
    /// One of a few values.
    Choice,
    /// Chips to tick.
    Chips,
    /// Several flags on one row.
    Toggles,
    /// Opens a paged list.
    List,
    /// Does one act.
    Button,
    /// Opens a sub-page.
    Page,
    /// Only says something.
    Text,
}

/// One `[[rows]]` table, every field the file may hold.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawRow {
    key: String,
    kind: Kind,
    section: Section,
    order: u16,
    #[serde(default)]
    advanced: bool,
    sub: Option<SubPage>,
    under: Option<String>,
    tie: Option<String>,
    style: Option<Style>,
    steps: Option<Vec<Value>>,
    step: Option<Value>,
    step_key: Option<String>,
    unit: Option<Unit>,
    never: Option<bool>,
    choices: Option<Vec<Value>>,
    choices_from: Option<ChoiceSource>,
    keys: Option<Vec<String>>,
    action: Option<Action>,
    opens: Option<SubPage>,
    names: Option<Vec<String>>,
    resets: Option<String>,
}

/// The field names a kind may hold beyond the common ones, as errors name them.
const STYLE: &str = "style";
const STEPS: &str = "steps";
const STEP: &str = "step";
const STEP_KEY: &str = "step_key";
const UNIT: &str = "unit";
const NEVER: &str = "never";
const CHOICES: &str = "choices";
const CHOICES_FROM: &str = "choices_from";
const KEYS: &str = "keys";
const ACTION: &str = "action";
const OPENS: &str = "opens";
const NAMES: &str = "names";
const RESETS: &str = "resets";

impl Kind {
    /// The fields this kind may hold beyond the common ones.
    const fn takes(self) -> &'static [&'static str] {
        match self {
            Self::Switch => &[STYLE, CHOICES],
            Self::Number => &[STEPS, STEP, STEP_KEY, UNIT, NEVER],
            Self::Choice => &[CHOICES, CHOICES_FROM, STYLE, NAMES],
            Self::Chips => &[CHOICES, UNIT],
            Self::Toggles => &[KEYS],
            Self::List | Self::Page => &[OPENS],
            Self::Button => &[ACTION, RESETS],
            Self::Text => &[],
        }
    }

    /// The kind as the file spells it.
    fn name(self) -> String {
        spelled(self)
    }
}

impl TryFrom<RawRow> for Row {
    type Error = String;

    fn try_from(mut raw: RawRow) -> Result<Self, String> {
        let built = raw.built();
        let (style, control, names) = built.map_err(|why| format!("row {}: {why}", raw.key))?;
        Ok(Self {
            key: raw.key,
            section: raw.section,
            order: raw.order,
            advanced: raw.advanced,
            sub: raw.sub,
            under: raw.under,
            tie: raw.tie,
            style,
            control,
            names,
            resets: raw.resets,
        })
    }
}

impl RawRow {
    /// The row's style, control and names, each its kind's own.
    fn built(&mut self) -> Result<(Option<Style>, Control, Vec<String>), String> {
        if let Some(field) = self.stray() {
            return Err(format!("a {} row takes no {field}", self.kind.name()));
        }
        self.placed()?;
        let style = self.style()?;
        let control = self.control()?;
        let names = self.names(&control)?;
        Ok((style, control, names))
    }

    /// A listed choice's names, one per value, none empty or repeated; none when the file gives none.
    fn names(&mut self, control: &Control) -> Result<Vec<String>, String> {
        let Some(names) = self.names.take() else {
            return Ok(Vec::new());
        };
        let Control::Choice(Choices::Listed(values)) = control else {
            return Err(format!("{NAMES} need listed {CHOICES}"));
        };
        if names.len() != values.len() {
            return Err(format!("{NAMES} must give one name per choice"));
        }
        if names.iter().any(String::is_empty) {
            return Err(format!("{NAMES} must not be empty"));
        }
        once(Some(names), NAMES, String::new)
    }

    /// Refuses a row on a sub-page that holds none, on a sub-page and the Advanced page at once, or on a sub-page while it
    /// opens another, as the way back leads to the section.
    fn placed(&self) -> Result<(), String> {
        match self.sub {
            Some(sub) if !sub.holds_rows() => Err(format!("{} holds no rows", spelled(sub))),
            Some(_) if self.advanced => Err("a row on a sub-page is not advanced".to_owned()),
            Some(_) if matches!(self.kind, Kind::List | Kind::Page) => Err(format!(
                "a {} row opens a sub-page, so it sits on none",
                self.kind.name()
            )),
            _ => Ok(()),
        }
    }

    /// The first field given that the row's kind does not take.
    fn stray(&self) -> Option<&'static str> {
        let given = [
            (self.style.is_some(), STYLE),
            (self.steps.is_some(), STEPS),
            (self.step.is_some(), STEP),
            (self.step_key.is_some(), STEP_KEY),
            (self.unit.is_some(), UNIT),
            (self.never.is_some(), NEVER),
            (self.choices.is_some(), CHOICES),
            (self.choices_from.is_some(), CHOICES_FROM),
            (self.keys.is_some(), KEYS),
            (self.action.is_some(), ACTION),
            (self.opens.is_some(), OPENS),
            (self.names.is_some(), NAMES),
            (self.resets.is_some(), RESETS),
        ];
        let takes = self.kind.takes();
        given
            .into_iter()
            .find_map(|(is, name)| (is && !takes.contains(&name)).then_some(name))
    }

    /// The row's style: chevrons by default for a choice; a switch may be a chord, a choice anything else.
    fn style(&self) -> Result<Option<Style>, String> {
        match (self.kind, self.style) {
            (Kind::Choice, None) => Ok(Some(Style::Chevrons)),
            (Kind::Switch, Some(Style::Chord)) | (_, None) => Ok(self.style),
            (Kind::Choice, Some(style)) if style != Style::Chord => Ok(Some(style)),
            (kind, Some(style)) => Err(format!(
                "a {} row cannot be drawn as {}",
                kind.name(),
                spelled(style)
            )),
        }
    }

    /// The control the kind builds from its own fields, which it needs.
    fn control(&mut self) -> Result<Control, String> {
        let kind = self.kind;
        let need = |field: &str| format!("a {} row needs {field}", kind.name());
        Ok(match kind {
            Kind::Switch => self.switch()?,
            Kind::Number => Control::Number {
                walk: self.walk()?,
                unit: self.unit.ok_or_else(|| need(UNIT))?,
                never: self.never.unwrap_or_default(),
            },
            Kind::Choice => Control::Choice(self.choice_values()?),
            Kind::Chips => Control::Chips {
                choices: once(self.choices.take(), CHOICES, || need(CHOICES))?,
                unit: self.unit,
            },
            Kind::Toggles => Control::Toggles(once(self.keys.take(), KEYS, || need(KEYS))?),
            Kind::List => Control::List(self.opens.ok_or_else(|| need(OPENS))?),
            Kind::Button => Control::Button(self.action.ok_or_else(|| need(ACTION))?),
            Kind::Page => Control::Opens(self.opens.ok_or_else(|| need(OPENS))?),
            Kind::Text => Control::Text,
        })
    }

    /// A plain switch, or one over the two words it lists.
    fn switch(&mut self) -> Result<Control, String> {
        match self.choices.take().as_deref() {
            None => Ok(Control::Switch),
            Some([Value::String(off), Value::String(on)]) if off != on => Ok(Control::Worded {
                off: off.clone(),
                on: on.clone(),
            }),
            Some(_) => Err(format!(
                "a {} row's {CHOICES} are its off word, then its on word",
                self.kind.name()
            )),
        }
    }

    /// The number's one walk: rising steps, a positive step or a step key.
    fn walk(&mut self) -> Result<Walk, String> {
        match (self.steps.take(), self.step.take(), self.step_key.take()) {
            (Some(steps), None, None) if !steps.is_empty() && rising(&steps) => {
                Ok(Walk::Steps(steps))
            }
            (Some(_), None, None) => Err(format!("{STEPS} must be numbers, each above the last")),
            (None, Some(step), None) if super::walk::number(&step).is_some_and(|s| s > 0.0) => {
                Ok(Walk::Step(step))
            }
            (None, Some(_), None) => Err(format!("{STEP} must be a number above 0")),
            (None, None, Some(key)) => Ok(Walk::StepKey(key)),
            _ => Err(format!(
                "a number row needs one of {STEPS}, {STEP} and {STEP_KEY}"
            )),
        }
    }

    /// A choice's values: listed, or from a source, never both.
    fn choice_values(&mut self) -> Result<Choices, String> {
        match (self.choices.take(), self.choices_from.take()) {
            (Some(_), Some(_)) => Err(format!(
                "a choice takes {CHOICES} or {CHOICES_FROM}, not both"
            )),
            (None, Some(source)) => Ok(Choices::From(source)),
            (listed, None) => {
                let need = || format!("a choice row needs {CHOICES} or {CHOICES_FROM}");
                once(listed, CHOICES, need).map(Choices::Listed)
            }
        }
    }
}

/// `items`, which must be given (else `need`), not empty and never repeat.
fn once<T: PartialEq>(
    items: Option<Vec<T>>,
    field: &str,
    need: impl FnOnce() -> String,
) -> Result<Vec<T>, String> {
    let items = items.ok_or_else(need)?;
    let first = |(i, item): (usize, &T)| !items.iter().skip(i + 1).any(|other| other == item);
    if items.is_empty() {
        Err(format!("{field} must not be empty"))
    } else if items.iter().enumerate().all(first) {
        Ok(items)
    } else {
        Err(format!("{field} must not repeat"))
    }
}

/// `name` as the file spells it, from its serde name.
fn spelled<T: Serialize>(name: T) -> String {
    let value = Value::try_from(name).ok();
    value
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// True when every step is a number above the one before.
fn rising(steps: &[Value]) -> bool {
    let numbers: Option<Vec<f64>> = steps.iter().map(super::walk::number).collect();
    numbers.is_some_and(|n| n.windows(2).all(|w| w[0] < w[1]))
}
