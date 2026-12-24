//! The desk's words set beforehand, so the ground's own thread draws them without a font.

use std::collections::BTreeMap;

use super::{Letters, Mask};

/// One word as it was set.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Word {
    size: (i32, i32),
    edges: Vec<i32>,
    mask: Mask,
}

/// The words, by their text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ready(BTreeMap<String, Word>);

impl Ready {
    /// Sets each of `texts` with `letters`.
    pub fn of<'a>(
        texts: impl Iterator<Item = &'a String>,
        letters: &dyn Letters,
    ) -> Result<Self, String> {
        let set = |text: &'a String| {
            let word = Word {
                size: letters.size(text)?,
                edges: letters.edges(text)?,
                mask: letters.mask(text)?,
            };
            Ok((text.clone(), word))
        };
        texts.map(set).collect::<Result<_, String>>().map(Self)
    }

    /// The word `text`.
    fn word(&self, text: &str) -> Result<&Word, String> {
        self.0
            .get(text)
            .ok_or_else(|| format!("the word {text:?} was not set"))
    }
}

impl Letters for Ready {
    fn size(&self, text: &str) -> Result<(i32, i32), String> {
        self.word(text).map(|w| w.size)
    }

    fn edges(&self, text: &str) -> Result<Vec<i32>, String> {
        self.word(text).map(|w| w.edges.clone())
    }

    fn mask(&self, text: &str) -> Result<Mask, String> {
        self.word(text).map(|w| w.mask.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Blocks;
    use super::*;

    #[test]
    fn a_word_set_beforehand_is_the_same_and_another_is_refused() {
        let (texts, letters) = (["Open".to_string(), "Copy".to_string()], Blocks(9));
        let ready = Ready::of(texts.iter(), &letters).expect("set");
        assert_eq!(ready.size("Open"), letters.size("Open"));
        assert_eq!(ready.edges("Copy"), letters.edges("Copy"));
        assert_eq!(ready.mask("Copy"), letters.mask("Copy"));
        assert!(
            ready
                .mask("Rename")
                .expect_err("not set")
                .contains("Rename")
        );
    }
}
