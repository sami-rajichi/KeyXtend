//! How a value is written where it stands, so no character of it ever ends that place.

use std::fmt::Write as _;

/// `value` between two tags.
pub(super) fn text(value: &str) -> String {
    let and = value.replace('&', "&amp;");
    and.replace('<', "&lt;").replace('>', "&gt;")
}

/// `value` inside an attribute's double quotes.
pub(super) fn attribute(value: &str) -> String {
    text(value).replace('"', "&quot;")
}

/// `value` as data inside a script element: JSON whose marks a page or a script could read are written by number.
pub(super) fn data(value: &serde_json::Value) -> String {
    let mut out = String::new();
    for c in value.to_string().chars() {
        match c {
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything that could end a place.
    const ALL: &str = "<b> \"&\" </script> ' \u{2028}";

    #[test]
    fn a_text_opens_no_tag_and_an_attribute_never_ends() {
        assert_eq!(text(ALL), "&lt;b&gt; \"&amp;\" &lt;/script&gt; ' \u{2028}");
        assert_eq!(attribute("a\"b<c"), "a&quot;b&lt;c");
    }

    #[test]
    fn data_ends_no_script_and_reads_back_the_same() {
        let written = data(&ALL.into());
        assert!(!written.contains(['<', '>', '&', '\u{2028}']), "{written}");
        assert_eq!(serde_json::from_str::<String>(&written).unwrap(), ALL);
    }
}
