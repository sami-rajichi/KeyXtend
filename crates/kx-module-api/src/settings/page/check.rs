//! A page checked against its owner's defaults, so a typo or a step of the wrong type fails a test, not the user; and
//! which rows are live.

use super::{Choices, Control, Page, Row, SubPage, Walk};
use crate::SettingsError;
use std::collections::HashSet;
use std::mem::discriminant;
use toml::{Table, Value};

impl Page {
    /// Checks the rows against the owner's defaults.
    ///
    /// # Errors
    /// `SettingsError::Invalid` naming the row when a key it shows or names is not in `defaults` or does not fit its
    /// default, its default reads as Custom, its `under` loops or is a toggles row's flag, or a key appears twice.
    pub fn check(&self, defaults: &Table) -> Result<(), SettingsError> {
        let mut seen = HashSet::new();
        let held: HashSet<&str> = (self.rows.iter().flat_map(flags))
            .map(String::as_str)
            .collect();
        for row in &self.rows {
            let mut keys = std::iter::once(&row.key).chain(flags(row));
            if let Some(twice) = keys.find(|k| !seen.insert(k.as_str())) {
                return Err(refused(&row.key, &format!("{twice} is listed twice")));
            }
            if let Some(under) = row.under.as_deref().filter(|u| held.contains(u)) {
                return Err(refused(
                    &row.key,
                    &format!("under {under} sits in a toggles row"),
                ));
            }
            if self.chain(row).is_none() {
                return Err(refused(&row.key, "sits under a loop of switches"));
            }
            row.check(defaults)?;
        }
        Ok(())
    }

    /// True when every switch above `row` is on: its `under`, that switch's own `under`, and so on.
    #[must_use]
    pub fn live(&self, row: &Row, values: &Table) -> bool {
        let on = |key: &&str| values.get(*key) == Some(&Value::Boolean(true));
        self.chain(row).is_some_and(|keys| keys.iter().all(on))
    }

    /// The farthest switch above `row` that is off, the one to turn on first; `None` when `row` is live or its
    /// switches loop.
    #[must_use]
    pub fn off_above<'a>(&'a self, row: &'a Row, values: &Table) -> Option<&'a str> {
        let on = |key: &&str| values.get(*key) == Some(&Value::Boolean(true));
        self.chain(row)?.into_iter().rev().find(|k| !on(k))
    }

    /// The switches above `row`, nearest first; `None` when they loop.
    fn chain<'a>(&'a self, row: &'a Row) -> Option<Vec<&'a str>> {
        let mut keys = Vec::new();
        let mut next = row.under.as_deref();
        while let Some(key) = next {
            if key == row.key || keys.contains(&key) {
                return None;
            }
            keys.push(key);
            let above = self.rows.iter().find(|r| r.key == key);
            next = above.and_then(|r| r.under.as_deref());
        }
        Some(keys)
    }
}

impl Row {
    /// Checks this row's setting, its `under`, its `tie` and the key it `resets` against the owner's defaults.
    fn check(&self, defaults: &Table) -> Result<(), SettingsError> {
        self.check_value(defaults)?;
        if let Some(under) = &self.under
            && !defaults.get(under).is_some_and(Value::is_bool)
        {
            return Err(refused(
                &self.key,
                &format!("under {under} is not a switch"),
            ));
        }
        if let Some(tie) = &self.tie
            && !defaults.contains_key(tie)
        {
            return Err(refused(&self.key, &format!("tie {tie} is not a setting")));
        }
        if let Some(key) = &self.resets
            && !defaults.contains_key(key)
        {
            return Err(refused(
                &self.key,
                &format!("resets {key} is not a setting"),
            ));
        }
        Ok(())
    }

    /// Checks the setting this row shows or edits against its default; a row keyed by its own id has none.
    fn check_value(&self, defaults: &Table) -> Result<(), SettingsError> {
        let own = || {
            defaults
                .get(&self.key)
                .ok_or_else(|| refused(&self.key, "is not a setting"))
        };
        let fits = match &self.control {
            // Keyboard parts flips its key as a switch.
            Control::Switch | Control::Opens(SubPage::Parts) => own()?.is_bool(),
            Control::Worded { off, on } => own()?.is_str() && off != on,
            Control::Number { walk, .. } => return self.check_walk(walk, own()?, defaults),
            Control::Choice(Choices::Listed(_)) | Control::Chips { .. } => {
                if self.is_custom(own()?) {
                    return Err(refused(&self.key, "its default is not among its choices"));
                }
                true
            }
            Control::Choice(Choices::From(_)) => own().map(|_| true)?,
            Control::Toggles(keys) => return check_flags(&self.key, keys, defaults),
            Control::List(sub) | Control::Opens(sub) if sub.edits_key() => own().map(|_| true)?,
            Control::List(_) | Control::Opens(_) | Control::Button(_) | Control::Text => true,
        };
        if fits {
            Ok(())
        } else {
            Err(refused(&self.key, "does not fit its default"))
        }
    }

    /// Checks that a number's default is a number, and its steps, step or step key's value are numbers of its type.
    fn check_walk(&self, walk: &Walk, now: &Value, defaults: &Table) -> Result<(), SettingsError> {
        if !(now.is_integer() || now.is_float()) {
            return Err(refused(&self.key, "does not fit its default"));
        }
        let like = |v: &Value| discriminant(v) == discriminant(now);
        let fits = match walk {
            Walk::Steps(steps) => steps.iter().all(like),
            Walk::Step(step) => like(step),
            Walk::StepKey(key) => {
                let Some(step) = defaults.get(key) else {
                    return Err(refused(
                        &self.key,
                        &format!("step_key {key} is not a setting"),
                    ));
                };
                like(step)
            }
        };
        if fits {
            Ok(())
        } else {
            Err(refused(
                &self.key,
                "its step is not the type of its default",
            ))
        }
    }
}

/// The flags a toggles row holds; none for another kind.
fn flags(row: &Row) -> &[String] {
    match &row.control {
        Control::Toggles(keys) => keys,
        _ => &[],
    }
}

/// Refuses toggles row `row` unless each of its `keys` is a switch in `defaults`.
fn check_flags(row: &str, keys: &[String], defaults: &Table) -> Result<(), SettingsError> {
    match keys
        .iter()
        .find(|k| !defaults.get(*k).is_some_and(Value::is_bool))
    {
        Some(key) => Err(refused(row, &format!("{key} is not a switch"))),
        None => Ok(()),
    }
}

/// `why` about the row keyed `key`, as a refusal.
fn refused(key: &str, why: &str) -> SettingsError {
    SettingsError::Invalid(format!("row {key}: {why}"))
}
