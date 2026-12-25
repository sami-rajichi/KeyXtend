//! The notices of the page's parts by others, as their makers wrote them.

use std::fmt::Write as _;

use super::super::escape;
use super::Writer;

/// Their language, whatever the page around them speaks.
const AS_WRITTEN: &str = "lang=\"en\" dir=\"ltr\"";

impl Writer<'_> {
    /// Writes every notice under the names of its parts.
    pub(super) fn notices(&mut self) {
        self.noticed = true;
        for notice in self.from.notices {
            let head = format!("{}: {}", notice.names.join(", "), notice.licence);
            let (head, text) = (escape::text(&head), escape::text(notice.text.trim()));
            // Writing to a string cannot fail.
            let _ = write!(
                self.out,
                "<h3 {AS_WRITTEN}>{head}</h3>\n<pre {AS_WRITTEN}>{text}</pre>\n"
            );
        }
    }
}
