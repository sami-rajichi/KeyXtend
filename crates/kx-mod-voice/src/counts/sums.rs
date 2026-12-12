//! Compare's Summary (Compare texts design, decision 3): each model's latest result with numbers per set text of one
//! language, added up and sorted best first.

use std::cmp::Ordering;

use kx_module_api::ports::Fingerprint;

use super::{Score, Scores};

/// One model's results over the set texts it read in one language.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Sum {
    /// The model file's fingerprint.
    pub model: Fingerprint,
    /// Words wrong over its texts, out of `words`.
    pub wrong: u32,
    /// The words of its texts.
    pub words: u32,
    /// Its mean wait over its texts, in ms, rounded.
    pub wait_ms: u32,
    /// The most memory one of its texts took, in MB.
    pub mb: u32,
    /// The set texts it read.
    pub read: u8,
}

impl Scores {
    /// Each model's latest result with numbers per set text of `lang` below place `of`, added up; a model `place` gives
    /// no place drops out. Best first: the least share wrong, the shortest wait, then `place`.
    #[must_use]
    pub fn sums(
        &self,
        lang: &str,
        of: u8,
        place: impl Fn(&Fingerprint) -> Option<usize>,
    ) -> Vec<Sum> {
        let mut each: Vec<(Fingerprint, Vec<(u8, &Score)>)> = Vec::new();
        let runs = self
            .boards()
            .iter()
            .filter(|b| b.lang == lang && b.text < of);
        let results = runs.flat_map(|b| b.scores.iter().map(move |s| (b.text, s)));
        for (text, score) in results.filter(|(_, s)| s.wrong.is_some()) {
            match each.iter_mut().find(|(m, _)| *m == score.model) {
                Some((_, texts)) => {
                    texts.retain(|(t, _)| *t != text);
                    texts.push((text, score));
                }
                None => each.push((score.model, vec![(text, score)])),
            }
        }
        let placed = each.into_iter().filter_map(|(model, texts)| {
            let scores: Vec<&Score> = texts.into_iter().map(|(_, s)| s).collect();
            Some((place(&model)?, sum(model, &scores)))
        });
        let mut sums: Vec<(usize, Sum)> = placed.collect();
        sums.sort_by(|(p, a), (q, b)| {
            let wait = a.wait_ms.cmp(&b.wait_ms);
            share(a, b).then(wait).then(p.cmp(q))
        });
        sums.into_iter().map(|(_, s)| s).collect()
    }
}

/// Model `model`'s `scores`, one per text, added up.
fn sum(model: Fingerprint, scores: &[&Score]) -> Sum {
    let n = u64::try_from(scores.len()).unwrap_or(u64::MAX).max(1);
    let total = |f: fn(&Score) -> u64| scores.iter().map(|s| f(s)).sum::<u64>();
    let wait = (total(|s| s.wait_ms.into()) + n / 2) / n;
    let held = |v: u64| u32::try_from(v).unwrap_or(u32::MAX);
    Sum {
        model,
        wrong: held(total(|s| s.wrong.unwrap_or_default().into())),
        words: held(total(|s| s.words.into())),
        wait_ms: held(wait),
        mb: scores.iter().map(|s| s.mb).max().unwrap_or_default(),
        read: u8::try_from(scores.len()).unwrap_or(u8::MAX),
    }
}

/// `a`'s share of words wrong against `b`'s, exactly; a sum with no words comes after every other.
fn share(a: &Sum, b: &Sum) -> Ordering {
    match (a.words, b.words) {
        (0, 0) => Ordering::Equal,
        (0, _) => Ordering::Greater,
        (_, 0) => Ordering::Less,
        (x, y) => {
            let ours = u64::from(a.wrong) * u64::from(y);
            ours.cmp(&(u64::from(b.wrong) * u64::from(x)))
        }
    }
}
