//! What the pictures of Dictation say in one language, all made up.

use serde::Deserialize;

/// `[said.*]`: the texts from which the test build draws its bar and its Voice panel
/// (`apps/keyxtend/src/posed/voice.rs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dictated {
    /// The language as the system names it.
    pub name: String,
    /// The text of one dictation.
    pub said: String,
    /// And of the one after it.
    pub later: String,
    /// A graphics card that nobody has.
    pub card: String,
    /// The folder of the models.
    pub folder: String,
}

impl Dictated {
    /// Each by the name that the test build reads.
    pub fn each(&self) -> [(&'static str, &str); 5] {
        [
            ("name", &self.name),
            ("said", &self.said),
            ("later", &self.later),
            ("card", &self.card),
            ("folder", &self.folder),
        ]
    }

    /// Refuses an empty text.
    pub fn check(&self) -> Result<(), String> {
        let empty = self.each().into_iter().find(|(_, text)| text.is_empty());
        empty.map_or(Ok(()), |(name, _)| Err(format!("no text for {name:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_is_missing_is_named() {
        let text = |text: &str| text.to_string();
        let said = Dictated {
            name: text("English"),
            said: text("One."),
            later: text("Two."),
            card: text("A card"),
            folder: String::new(),
        };
        assert!(said.check().is_err_and(|why| why.contains("folder")));
        let folder = text("D:/models");
        assert_eq!(Dictated { folder, ..said }.check(), Ok(()));
    }
}
