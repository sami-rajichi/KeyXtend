//! Compare's numbers by text (Compare texts design, decision 3): each result keeps its text's place, a text read again
//! replaces only its models' results with numbers, and a language's texts read and latest run are found.

use super::*;

/// Model `m`'s numbers.
fn score(m: u8) -> Score {
    Score {
        model: print(m),
        wrong: Some(2),
        words: 20,
        wait_ms: 900,
        mb: 800,
    }
}

/// A French run of text `text` on day `n` by models `models`.
fn board(text: u8, n: u8, models: &[u8]) -> Board {
    Board {
        lang: "fr".into(),
        text,
        day: day(n),
        auto: false,
        card: None,
        scores: models.iter().map(|m| score(*m)).collect(),
    }
}

#[test]
fn each_result_keeps_its_texts_place_and_a_text_read_again_replaces_only_its_models() {
    let mut scores = Scores::default();
    scores.put(board(0, 10, &[1, 2]));
    scores.put(board(2, 11, &[1]));
    scores.put(board(0, 12, &[1]));
    let kept: Vec<(u8, Date, Vec<Fingerprint>)> = (scores.boards().iter())
        .map(|b| (b.text, b.day, b.scores.iter().map(|s| s.model).collect()))
        .collect();
    let want = [
        (0, day(10), vec![print(2)]),
        (2, day(11), vec![print(1)]),
        (0, day(12), vec![print(1)]),
    ];
    assert_eq!(kept, want, "each run in the order it was kept");
    assert_eq!(scores.read("fr"), [0, 2].into());
    assert!(scores.read("en").is_empty());
    assert_eq!(
        scores.get("fr").map(|b| b.day),
        Some(day(12)),
        "the last run"
    );
}

#[test]
fn the_last_run_is_the_latest_kept_even_on_the_same_day() {
    let mut scores = Scores::default();
    scores.put(board(3, 12, &[1]));
    scores.put(board(0, 12, &[2]));
    let last = |s: &Scores| s.get("fr").map(|b| b.text);
    assert_eq!(
        last(&scores),
        Some(0),
        "the latest run, not the highest place"
    );
    scores.put(board(4, 11, &[3]));
    assert_eq!(last(&scores), Some(0), "a run of an earlier day is older");
}

#[test]
fn a_result_with_no_count_never_replaces_one_with_numbers() {
    let mut scores = Scores::default();
    scores.put(board(1, 10, &[1, 2]));
    let uncounted = |mut b: Board| {
        b.scores.iter_mut().for_each(|s| s.wrong = None);
        b
    };
    assert!(!scores.put(uncounted(board(1, 12, &[1]))), "nothing kept");
    let mut mixed = board(1, 12, &[1, 2]);
    if let Some(first) = mixed.scores.first_mut() {
        first.wrong = None;
    }
    assert!(scores.put(mixed));
    let kept: Vec<(Date, Fingerprint, Option<u16>)> = (scores.boards().iter())
        .flat_map(|b| b.scores.iter().map(|s| (b.day, s.model, s.wrong)))
        .collect();
    let want = [(day(10), print(1), Some(2)), (day(12), print(2), Some(2))];
    assert_eq!(kept, want, "model 1 keeps its earlier numbers");
    scores.put(uncounted(board(2, 13, &[1])));
    assert!(
        scores.put(uncounted(board(2, 14, &[1]))),
        "no count replaces none"
    );
    assert_eq!(scores.read("fr"), [1, 2].into());
}

#[test]
fn a_run_whose_models_all_ran_again_goes() {
    let mut scores = Scores::default();
    scores.put(board(1, 10, &[1]));
    scores.put(board(1, 12, &[1, 3]));
    let days: Vec<Date> = scores.boards().iter().map(|b| b.day).collect();
    assert_eq!(days, [day(12)]);
}
