//! The Settings window's title in each language, from kx-ui's own Fluent texts, so its Start-menu entry and its taskbar
//! button say the same words.

use super::config::Titles;

/// What starts and ends a Fluent placeable, and what joins a message or an attribute to its text.
const OPEN: char = '{';
const CLOSE: char = '}';
const EQUALS: char = '=';
/// What starts an attribute's name.
const DOT: char = '.';

/// The text of the `titles` message's attribute in the Fluent file `text`, with the app's name for its term; `None`
/// when either is missing or the text holds another placeable.
pub(super) fn title(text: &str, titles: &Titles) -> Option<String> {
    let app = entry(text.lines(), &titles.term)?;
    let mut lines = text
        .lines()
        .skip_while(|l| entry_name(l) != Some(&titles.message));
    lines.next()?;
    let attributes =
        lines.take_while(|l| l.starts_with(char::is_whitespace) || l.trim().is_empty());
    let name = format!("{DOT}{}", titles.attribute);
    let found = attributes.map(str::trim).find_map(|l| value(l, &name))?;
    let filled = fill(found, &titles.term, &app);
    (!filled.contains([OPEN, CLOSE])).then_some(filled)
}

/// The text of the entry named `name` among `lines`, which start at the line's first column.
fn entry<'a>(mut lines: impl Iterator<Item = &'a str>, name: &str) -> Option<String> {
    lines.find_map(|l| value(l, name)).map(str::to_owned)
}

/// The name of the entry the line `line` starts, if it starts one at its first column.
fn entry_name(line: &str) -> Option<&str> {
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    line.split_once(EQUALS).map(|(name, _)| name.trim())
}

/// The text after `name =` on `line`, trimmed and not empty.
fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let (left, right) = line.split_once(EQUALS)?;
    let right = right.trim();
    (left.trim() == name && !right.is_empty()).then_some(right)
}

/// `text` with every placeable of `term`, spaced or not, as `app`.
fn fill(text: &str, term: &str, app: &str) -> String {
    let spaced = format!("{OPEN} {term} {CLOSE}");
    let tight = format!("{OPEN}{term}{CLOSE}");
    text.replace(&spaced, app).replace(&tight, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles() -> Titles {
        Titles {
            dir: "crates/kx-ui/i18n".into(),
            message: "window".into(),
            attribute: "settings".into(),
            term: "-app".into(),
        }
    }

    #[test]
    fn the_shipped_titles_read_in_every_language() {
        let shipped = [
            (
                include_str!("../../../crates/kx-ui/i18n/en.ftl"),
                "KeyXtend Settings",
            ),
            (
                include_str!("../../../crates/kx-ui/i18n/fr.ftl"),
                "Paramètres de KeyXtend",
            ),
            (
                include_str!("../../../crates/kx-ui/i18n/ar.ftl"),
                "إعدادات KeyXtend",
            ),
        ];
        for (text, want) in shipped {
            assert_eq!(title(text, &titles()).as_deref(), Some(want));
        }
    }

    #[test]
    fn only_the_messages_own_attribute_counts() {
        let text = "-app = K\nother =\n    .settings = Wrong\nwindow =\n    .menu = { -app } menu\n    .settings = {-app} S\nlast = x\n";
        assert_eq!(title(text, &titles()).as_deref(), Some("K S"));
    }

    #[test]
    fn a_missing_term_attribute_or_other_placeable_gives_none() {
        let texts = [
            "window =\n    .settings = { -app } S\n",
            "-app = K\nwindow =\n    .menu = M\n",
            "-app = K\nwindow =\n    .settings = { $n } S\n",
            "-app = K\nwindow =\nnext =\n    .settings = S\n",
        ];
        for text in texts {
            assert_eq!(title(text, &titles()), None, "{text:?}");
        }
    }
}
