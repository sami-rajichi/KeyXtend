//! Compare's Summary (Compare texts design, decision 3): each model's latest result per text adds up, a text read again
//! replaces its result, a model that failed or had no count keeps its earlier one, rows sort by share wrong (texts with
//! no words last), then the wait, then the order's place, a model the order does not place drops out, and only the
//! list's texts count.

use proptest::prelude::*;

use super::*;

/// The set texts the language has.
const OF: u8 = 5;

/// Model `m`'s numbers: `wrong` of `words`, its wait and its memory.
fn score(m: u8, wrong: u16, words: u16, wait_ms: u32, mb: u32) -> Score {
    Score {
        model: print(m),
        wrong: Some(wrong),
        words,
        wait_ms,
        mb,
    }
}

/// A French run of text `text` on day `n`.
fn run(text: u8, n: u8, scores: Vec<Score>) -> Board {
    Board {
        lang: "fr".into(),
        text,
        day: day(n),
        auto: false,
        card: None,
        scores,
    }
}

/// Each model's place in the order: its number.
fn by_number(m: &Fingerprint) -> Option<usize> {
    (0..=u8::MAX).position(|n| print(n) == *m)
}

/// The French Summary of `scores`, each model placed by its number.
fn summed(scores: &Scores) -> Vec<Sum> {
    scores.sums("fr", OF, by_number)
}

#[test]
fn a_models_latest_result_per_text_adds_up() {
    let mut scores = Scores::default();
    scores.put(run(0, 10, vec![score(1, 2, 20, 900, 800)]));
    scores.put(run(1, 11, vec![score(1, 1, 30, 1_100, 900)]));
    scores.put(run(3, 12, vec![score(1, 0, 10, 1_000, 700)]));
    let want = Sum {
        model: print(1),
        wrong: 3,
        words: 60,
        wait_ms: 1_000,
        mb: 900,
        read: 3,
    };
    assert_eq!(summed(&scores), [want]);
    scores.put(run(4, 13, vec![score(1, 0, 10, 1_002, 700)]));
    assert_eq!(summed(&scores)[0].wait_ms, 1_001, "the mean, rounded");
}

#[test]
fn reading_a_text_again_replaces_its_result() {
    let mut scores = Scores::default();
    scores.put(run(0, 10, vec![score(1, 5, 20, 900, 800)]));
    scores.put(run(0, 12, vec![score(1, 1, 20, 700, 600)]));
    let sum = summed(&scores)[0];
    assert_eq!(
        (sum.wrong, sum.words, sum.wait_ms, sum.mb),
        (1, 20, 700, 600)
    );
    assert_eq!(sum.read, 1);
}

#[test]
fn a_model_that_failed_or_had_no_count_keeps_its_earlier_result() {
    let mut scores = Scores::default();
    let first = vec![score(1, 2, 20, 900, 800), score(2, 4, 20, 900, 800)];
    scores.put(run(0, 10, first));
    scores.put(run(0, 12, vec![score(2, 1, 20, 900, 800)]));
    let uncounted = Score {
        wrong: None,
        ..score(1, 0, 0, 500, 500)
    };
    scores.put(run(0, 13, vec![uncounted]));
    let got: Vec<(Fingerprint, u32)> = summed(&scores).iter().map(|s| (s.model, s.wrong)).collect();
    assert_eq!(got, [(print(2), 1), (print(1), 2)]);
}

#[test]
fn rows_sort_by_share_wrong_then_wait_then_the_orders_place() {
    let mut scores = Scores::default();
    let all = vec![
        score(1, 2, 20, 900, 800),
        score(2, 1, 20, 1_500, 800),
        score(3, 2, 20, 800, 800),
        score(4, 2, 20, 800, 800),
        score(5, 3, 40, 2_000, 800),
    ];
    scores.put(run(0, 10, all));
    let order = [2, 4, 3, 5, 1].map(print);
    let place = |m: &Fingerprint| order.iter().position(|o| o == m);
    let got: Vec<Fingerprint> = (scores.sums("fr", OF, place).iter())
        .map(|s| s.model)
        .collect();
    assert_eq!(
        got,
        [2, 5, 4, 3, 1].map(print),
        "5% then 7.5%, then 10% by wait, then by place"
    );
}

#[test]
fn a_model_whose_texts_had_no_words_comes_after_every_other() {
    let mut scores = Scores::default();
    let all = vec![
        score(1, 0, 0, 500, 800),
        score(2, 19, 20, 900, 800),
        score(3, 0, 0, 400, 800),
    ];
    scores.put(run(0, 10, all));
    let got: Vec<Fingerprint> = summed(&scores).iter().map(|s| s.model).collect();
    assert_eq!(
        got,
        [2, 3, 1].map(print),
        "95% wrong first, then the two with no words by wait"
    );
}

#[test]
fn a_model_the_order_does_not_place_drops_out() {
    let mut scores = Scores::default();
    scores.put(run(
        0,
        10,
        vec![score(1, 2, 20, 900, 800), score(2, 0, 20, 900, 800)],
    ));
    let place = |m: &Fingerprint| (*m == print(1)).then_some(0);
    let got: Vec<Fingerprint> = (scores.sums("fr", OF, place).iter())
        .map(|s| s.model)
        .collect();
    assert_eq!(got, [print(1)]);
}

#[test]
fn only_the_languages_texts_in_its_list_count() {
    let mut scores = Scores::default();
    scores.put(run(0, 10, vec![score(1, 2, 20, 900, 800)]));
    scores.put(run(OF, 11, vec![score(1, 9, 20, 900, 800)]));
    let mut english = run(1, 12, vec![score(1, 9, 20, 900, 800)]);
    english.lang = "en".into();
    scores.put(english);
    let sum = summed(&scores)[0];
    assert_eq!(
        (sum.wrong, sum.read),
        (2, 1),
        "a place past the list and English left out"
    );
    assert!(
        scores.sums("fr", 0, by_number).is_empty(),
        "no texts, no Summary"
    );
}

/// Any French or English run of a text among the first three, each model at most once.
fn runs() -> impl Strategy<Value = Vec<Board>> {
    let counted = prop::option::of(0..20_u16);
    let score = (counted, 1..40_u16, 0..3_000_u32, 0..2_000_u32);
    let scores = prop::collection::btree_map(0..4_u8, score, 0..4);
    let lang = prop::sample::select(vec!["fr", "en"]);
    let board = (lang, 0..3_u8, 1..28_u8, scores).prop_map(|(lang, text, n, scores)| Board {
        lang: lang.into(),
        text,
        day: day(n),
        auto: false,
        card: None,
        scores: (scores.into_iter())
            .map(|(m, (wrong, words, wait_ms, mb))| Score {
                model: print(m),
                wrong,
                words,
                wait_ms,
                mb,
            })
            .collect(),
    });
    prop::collection::vec(board, 0..8)
}

/// The latest French result with numbers per text and model, as each run in turn would keep it.
fn latest(runs: &[Board]) -> Vec<(u8, Score)> {
    let mut kept: Vec<(u8, Score)> = Vec::new();
    for run in runs.iter().filter(|b| b.lang == "fr") {
        for s in run.scores.iter().filter(|s| s.wrong.is_some()) {
            kept.retain(|(text, k)| !(*text == run.text && k.model == s.model));
            kept.push((run.text, s.clone()));
        }
    }
    kept
}

proptest! {
    #[test]
    fn the_sums_are_the_latest_kept_results_whatever_their_order(runs in runs()) {
        let scores = Scores::new(runs.clone());
        let kept = latest(&runs);
        for sum in summed(&scores) {
            let mine = kept.iter().filter(|(_, s)| s.model == sum.model);
            let (wrong, words, read) = mine.fold((0, 0, 0), |(w, n, r), (_, s)| {
                (w + u32::from(s.wrong.unwrap_or_default()), n + u32::from(s.words), r + 1)
            });
            prop_assert_eq!((sum.wrong, sum.words, sum.read), (wrong, words, read));
        }
        let models = |list: Vec<Fingerprint>| list.into_iter().collect::<std::collections::HashSet<_>>();
        let summed_models: Vec<Fingerprint> = summed(&scores).iter().map(|s| s.model).collect();
        let kept_models: Vec<Fingerprint> = kept.iter().map(|(_, s)| s.model).collect();
        prop_assert_eq!(models(summed_models).len(), models(kept_models).len());
    }
}
