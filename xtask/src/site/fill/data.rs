//! The data a template gives the site's script: JSON whose places take a text's words or a fact's own value.

use kx_theme::Rgba;
use serde_json::Value;

use super::super::escape;
use super::super::holes::{Hole, Part};
use super::Writer;
use super::attrs::is_token;

/// What stands for each place while the typed part is read.
const PROBE: &str = "null";

/// Whether only a machine reads `text`: a token, a name with capitals inside, as `leftClick`, or a colour.
fn is_machines(text: &str) -> bool {
    let name = |c: char| c.is_ascii_alphanumeric();
    let named = text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(name);
    named || is_token(text) || Rgba::parse(text).is_ok()
}

/// The first words typed in `value` that a person could read, if any.
fn typed(value: &Value) -> Option<&str> {
    match value {
        Value::String(text) => (!is_machines(text)).then_some(text),
        Value::Array(all) => all.iter().find_map(typed),
        Value::Object(all) => {
            let key = |k: &str| k.chars().any(|c| !c.is_ascii_alphanumeric() && c != '-');
            let keys = all.keys().find(|k| key(k)).map(String::as_str);
            keys.or_else(|| all.values().find_map(typed))
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => None,
    }
}

impl Writer<'_> {
    /// Writes the content `data` of a script element, which must read as JSON.
    pub(super) fn data(&mut self, at: &str, data: &str) {
        let (mut out, mut probe) = (String::new(), String::new());
        for part in self.split(at, data) {
            match part {
                Part::Typed(typed) => {
                    out.push_str(typed);
                    probe.push_str(typed);
                }
                Part::Hole(hole) => {
                    out.push_str(&escape::data(&self.worth(at, &hole)));
                    probe.push_str(PROBE);
                }
            }
        }
        if serde_json::from_str::<Value>(&out).is_err() {
            self.faults
                .add(at, "this data is no JSON once it is filled");
        } else if let Ok(probe) = serde_json::from_str::<Value>(&probe)
            && let Some(words) = typed(&probe)
        {
            self.typed(at, words);
        }
        self.out.push_str(&out);
    }

    /// The value of `hole` as data: a setting's own, or words.
    fn worth(&mut self, at: &str, hole: &Hole) -> Value {
        let Hole::Fact(name) = hole else {
            return self.hole(at, hole).into();
        };
        let found = self.from.facts.raw(self.lang(), name);
        found.unwrap_or_else(|why| {
            self.faults.add(at, why);
            Value::Null
        })
    }
}
