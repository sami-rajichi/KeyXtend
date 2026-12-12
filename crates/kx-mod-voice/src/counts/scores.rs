//! Compare's results per language and set text (Compare texts design, decision 3): the day, where the models ran, and
//! each model's numbers by its file's fingerprint; a model keeps only its latest result for each text, one with numbers
//! over one without. The recording and the texts are never kept.

use std::collections::BTreeSet;

use kx_module_api::ports::{CardId, Date, Fingerprint, fits_iso};

/// One model's numbers in a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    /// The model file's fingerprint; the panel names it from the table or the folder.
    pub model: Fingerprint,
    /// Words wrong, out of `words`; `None` for a language with no set text.
    pub wrong: Option<u16>,
    /// The set text's words.
    pub words: u16,
    /// How long its text took, in ms.
    pub wait_ms: u32,
    /// The most memory its job took, in MB.
    pub mb: u32,
}

/// One run of one set text in one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    /// The language, an ISO 639 code.
    pub lang: String,
    /// The set text's place in the list, from 0; free speech and an older build's runs count as the first.
    pub text: u8,
    /// The local day it ran.
    pub day: Date,
    /// The device was Automatic.
    pub auto: bool,
    /// The card the models ran on; `None` for the processor.
    pub card: Option<CardId>,
    /// Each model's numbers, in the order they ran.
    pub scores: Vec<Score>,
}

/// The runs kept, oldest first; the store reads the first text's back before the others'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scores(Vec<Board>);

impl Scores {
    /// The runs of `boards`, as the store loaded them, each kept as `put` keeps it.
    #[must_use]
    pub fn new(boards: Vec<Board>) -> Self {
        let mut scores = Self::default();
        for board in boards {
            scores.put(board);
        }
        scores
    }

    /// Every run kept.
    #[must_use]
    pub fn boards(&self) -> &[Board] {
        &self.0
    }

    /// Keeps `board`: each of its models' result replaces that model's older one for the same language and text, but a
    /// result with no count never replaces one with numbers; a run left with none goes. False, keeping nothing, when
    /// its language is no ISO code (`fits_iso`) or each of its results gave way to one with numbers.
    pub fn put(&mut self, mut board: Board) -> bool {
        if !fits_iso(&board.lang) {
            return false;
        }
        let same = |old: &Board| old.lang == board.lang && old.text == board.text;
        let counted = |m: &Fingerprint| {
            let olds = self.0.iter().filter(|old| same(old));
            olds.flat_map(|old| &old.scores)
                .any(|s| s.model == *m && s.wrong.is_some())
        };
        let had = board.scores.len();
        (board.scores).retain(|s| s.wrong.is_some() || !counted(&s.model));
        if had > 0 && board.scores.is_empty() {
            return false;
        }
        let ran = |s: &Score| board.scores.iter().any(|n| n.model == s.model);
        self.0.retain_mut(|old| {
            if !same(old) {
                return true;
            }
            old.scores.retain(|s| !ran(s));
            !old.scores.is_empty()
        });
        self.0.push(board);
        true
    }

    /// The latest run of `lang`, which the home list's Last run names by its day: of its latest day, the one kept last.
    /// After a restart the first text's runs read back first, so a tie may name another run of that same day.
    #[must_use]
    pub fn get(&self, lang: &str) -> Option<&Board> {
        let runs = self.0.iter().filter(|b| b.lang == lang);
        runs.max_by_key(|b| b.day)
    }

    /// The places of the set texts `lang` has results for.
    #[must_use]
    pub fn read(&self, lang: &str) -> BTreeSet<u8> {
        let runs = self.0.iter().filter(|b| b.lang == lang);
        runs.map(|b| b.text).collect()
    }
}
