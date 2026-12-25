//! One manifest file as YAML: each value a quoted text, lists of texts, and one list of installers. Every value is
//! checked against the field's limits in the listing table.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The first line, which names the file's schema to editors, as winget's own tools write it.
const SCHEMA_LINE: &str = "# yaml-language-server: $schema=";
/// What starts a list's item, and what lines up the item's other fields under its first.
const ITEM: &str = "- ";
const UNDER: &str = "  ";

/// A file being written.
pub(super) struct Doc<'a> {
    out: String,
    limits: &'a BTreeMap<String, [usize; 2]>,
}

impl<'a> Doc<'a> {
    /// A file whose schema is at `schema`, checked against `limits`.
    pub(super) fn new(schema: &str, limits: &'a BTreeMap<String, [usize; 2]>) -> Self {
        Self {
            out: format!("{SCHEMA_LINE}{schema}\n\n"),
            limits,
        }
    }

    /// `key: "value"`.
    pub(super) fn text(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.fits(key, value)?;
        let _ = writeln!(self.out, "{key}: {}", quoted(value));
        Ok(())
    }

    /// `key:` and one `- "item"` line each.
    pub(super) fn list(&mut self, key: &str, items: &[String]) -> Result<(), String> {
        let _ = writeln!(self.out, "{key}:");
        for item in items {
            self.fits(key, item)?;
            let _ = writeln!(self.out, "{ITEM}{}", quoted(item));
        }
        Ok(())
    }

    /// `key:` and one item of several `field: "value"` lines.
    pub(super) fn item(&mut self, key: &str, fields: &[(&str, String)]) -> Result<(), String> {
        let _ = writeln!(self.out, "{key}:");
        for (n, (field, value)) in fields.iter().enumerate() {
            self.fits(field, value)?;
            let lead = if n == 0 { ITEM } else { UNDER };
            let _ = writeln!(self.out, "{lead}{field}: {}", quoted(value));
        }
        Ok(())
    }

    /// The file's text.
    pub(super) fn finish(self) -> String {
        self.out
    }

    /// Refuses `value` outside the limits of `key`, when the table names them.
    fn fits(&self, key: &str, value: &str) -> Result<(), String> {
        let Some(&[fewest, most]) = self.limits.get(key) else {
            return Ok(());
        };
        let count = value.chars().count();
        if (fewest..=most).contains(&count) {
            Ok(())
        } else {
            Err(format!(
                "{key} has {count} characters, not {fewest} to {most}: {value:.40}"
            ))
        }
    }
}

/// `value` as a double-quoted YAML text: a backslash, a quote and each control character escaped.
pub(super) fn quoted(value: &str) -> String {
    let mut out = String::from('"');
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quoted_text_escapes_what_yaml_needs() {
        assert_eq!(quoted("a \"b\" \\ c\nd\te"), r#""a \"b\" \\ c\nd\u0009e""#);
        assert_eq!(quoted("الكمبيوتر"), "\"الكمبيوتر\"");
    }

    #[test]
    fn each_value_is_checked_against_its_field() {
        let limits = BTreeMap::from([("Tags".to_owned(), [1, 3])]);
        let mut doc = Doc::new("s", &limits);
        assert!(doc.text("Other", "any length").is_ok());
        assert!(doc.list("Tags", &["abc".into()]).is_ok());
        assert!(doc.list("Tags", &["abcd".into()]).is_err());
        assert!(doc.item("Tags", &[("Tags", String::new())]).is_err());
    }

    #[test]
    fn an_item_lines_up_its_fields() {
        let limits = BTreeMap::new();
        let mut doc = Doc::new("s", &limits);
        doc.text("A", "1").unwrap();
        doc.item("I", &[("B", "2".into()), ("C", "3".into())])
            .unwrap();
        doc.list("L", &["x".into()]).unwrap();
        let want = "# yaml-language-server: $schema=s\n\nA: \"1\"\nI:\n- B: \"2\"\n  C: \"3\"\nL:\n- \"x\"\n";
        assert_eq!(doc.finish(), want);
    }
}
