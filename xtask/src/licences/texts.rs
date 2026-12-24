//! Licence texts, each kept once however many parts share it, under a number or a name.

/// The line that starts each text after a list.
const RULE: &str =
    "================================================================================";

/// Texts in the order they came, each with its title.
#[derive(Debug, Default)]
pub(super) struct Texts(Vec<(String, String)>);

impl Texts {
    /// The place of `text`, counted from 1: the same for two that differ only in their spaces and line ends.
    pub(super) fn number(&mut self, text: &str) -> usize {
        let same = |kept: &str| kept.split_whitespace().eq(text.split_whitespace());
        if let Some(at) = self.0.iter().position(|(_, kept)| same(kept)) {
            return at + 1;
        }
        let number = self.0.len() + 1;
        self.0.push((number.to_string(), text.to_string()));
        number
    }

    /// Adds `text` under `title`, unless one has that title.
    pub(super) fn named(&mut self, title: &str, text: &str) {
        if self.0.iter().all(|(kept, _)| kept != title) {
            self.0.push((title.to_string(), text.to_string()));
        }
    }

    /// Every text under its title.
    pub(super) fn write(&self) -> String {
        let one = |(title, text): &(String, String)| {
            let text = text.replace("\r\n", "\n");
            format!("\n{RULE}\n[{title}]\n\n{}\n", text.trim_end())
        };
        self.0.iter().map(one).collect()
    }
}
