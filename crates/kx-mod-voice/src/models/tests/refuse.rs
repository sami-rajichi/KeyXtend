//! The table refuses a broken row or order, so a bad edit fails its test instead of reaching a download.

use super::*;

/// The compiled-in text.
const TEXT: &str = include_str!("../../../models.toml");
/// The first row's address and fingerprint, which the edits below break.
const LINK: &str = "https://huggingface.co/handy-computer/whisper-small-gguf/resolve/4afdc7942ecf1997f359deae48a63506b062eac4/whisper-small-Q5_K_M.gguf";
const SHA: &str = "326cd00c3e7217c751667c7c1600eaf7e0de174e186ca2c16b4bf590251c3c3b";
/// The first row's commit.
const REV: &str = "4afdc7942ecf1997f359deae48a63506b062eac4";
/// The start of the English order, its default first.
const EN: &str = "\"cohere-2-nano-q8\", \"parakeet-v3-q8\", \"whisper-small-q5km\"";
/// The English default, which the edits below move.
const HEAD: &str = "cohere-2-nano-q8";
/// The streaming model, last in every order it is in.
const NEMOTRON: &str = "nemotron-unified-0.6b-q8";
/// The general order's heading; that order ends the text.
const GENERAL: &str = "[general]\ntested = 2026-11-14\n";

/// The table with each pair's first `from` replaced by its `to`, in turn.
fn edits(pairs: &[(&str, &str)]) -> Result<Table, TableError> {
    let text = pairs.iter().fold(TEXT.to_owned(), |text, (from, to)| {
        assert!(text.contains(from), "{from}");
        text.replacen(from, to, 1)
    });
    Table::parse(&text)
}

/// The row error one edit gives.
fn row_err(from: &str, to: &str) -> Option<RowError> {
    match edits(&[(from, to)]) {
        Err(TableError::Row { why, .. }) => Some(why),
        _ => None,
    }
}

/// The language and order error the edits give.
fn order_err(pairs: &[(&str, &str)]) -> Option<(String, OrderError)> {
    match edits(pairs) {
        Err(TableError::Order { lang, why }) => Some((lang, why)),
        _ => None,
    }
}

/// The table with its general order written as `ids`.
fn with_general(ids: &[&str]) -> Result<Table, TableError> {
    let (head, _) = TEXT.split_once(GENERAL).unwrap();
    let ids: Vec<String> = ids.iter().map(|id| format!("\"{id}\"")).collect();
    Table::parse(&format!("{head}{GENERAL}models = [{}]\n", ids.join(", ")))
}

/// The general order's ids as shipped.
fn general_ids() -> Vec<&'static str> {
    let rows = shipped().general().rows;
    rows.into_iter().map(|r| r.id.as_str()).collect()
}

#[test]
fn the_shipped_text_parses() {
    assert_eq!(Table::parse(TEXT).map(|t| t.rows().len()), Ok(11));
}

#[test]
fn a_bad_fingerprint_is_refused() {
    let (upper, long) = (SHA.to_uppercase(), format!("{SHA}00"));
    for bad in [&SHA[1..], "zz", upper.as_str(), long.as_str()] {
        assert_eq!(row_err(SHA, bad), Some(RowError::Print), "{bad}");
    }
}

#[test]
fn an_address_that_is_not_https_at_a_fixed_revision_on_a_listed_host_is_refused() {
    let bad = [
        LINK.replace(REV, "main"),
        LINK.replace(REV, &REV[..7]),
        LINK.replace("huggingface.co", "example.com"),
        LINK.replace("huggingface.co", "us.aws.cdn.hf.co"),
        LINK.replace("huggingface.co", ".hf.co"),
        LINK.replace("Q5_K_M.gguf", "Q8_0.gguf"),
        LINK.replace("https://", "http://"),
        "https://huggingface.co/a b".to_owned(),
    ];
    for link in bad {
        assert_eq!(row_err(LINK, &link), Some(RowError::Link), "{link}");
    }
    let none = format!("links = [\"{LINK}\"]");
    assert_eq!(row_err(&none, "links = []"), Some(RowError::Link));
    let hosts = "hosts = [\"huggingface.co\", \".hf.co\"]";
    for to in [
        "hosts = []",
        "hosts = [\"huggingface.co\", \".co\"]",
        "hosts = [\"huggingface.co\", \"a b\"]",
    ] {
        assert_eq!(row_err(hosts, to), Some(RowError::Link), "{to}");
    }
}

#[test]
fn a_bad_field_is_refused_with_its_rule() {
    let file = "file = \"whisper-small-Q5_K_M.gguf\"";
    let origin = "origin = \"https://github.com/openai/whisper\"";
    let cases = [
        ("bytes = 193749056", "bytes = 0", RowError::Bytes),
        (
            "licence = \"MIT\"",
            "licence = \"GPL-3.0\"",
            RowError::Licence,
        ),
        (
            "runner = \"transcribe\"",
            "runner = \"whisper\"",
            RowError::Runner,
        ),
        (file, "file = \"whisper-small.exe\"", RowError::File),
        (file, "file = \"..\\\\x.gguf\"", RowError::File),
        (file, "file = \"NUL.gguf\"", RowError::File),
        ("cpu_mb = 1216", "cpu_mb = 0", RowError::Memory),
        ("card_mb = 448", "card_mb = 70000", RowError::Memory),
        ("name = \"Whisper Small\"", "name = \"\"", RowError::Name),
        ("short = \"Whisper Small\"", "short = \"\"", RowError::Name),
        (
            "short = \"Whisper Small\"",
            "short = \"a\u{202E}b\"",
            RowError::Name,
        ),
        ("credit = \"OpenAI\"", "credit = \"\"", RowError::Credit),
        (origin, "origin = \"http://x\"", RowError::Credit),
    ];
    for (from, to, why) in cases {
        assert_eq!(row_err(from, to), Some(why), "{to}");
    }
}

#[test]
fn bad_languages_are_refused() {
    // The first row's languages, through the brace that closes them.
    let start = TEXT.find("langs = {").unwrap();
    let first = &TEXT[start..start + TEXT[start..].find("\n}\n").unwrap() + 2];
    let bad = [
        "{}",
        "{ \"fr-FR\" = \"fr\" }",
        "{ ar = \"\" }",
        "{ ar = \"ع\" }",
    ];
    for langs in bad {
        let to = format!("langs = {langs}");
        assert_eq!(row_err(first, &to), Some(RowError::Langs), "{langs}");
    }
}

#[test]
fn a_left_file_that_is_a_rows_or_no_plain_model_file_is_refused() {
    let left = format!("\"{}\"", shipped().left()[0]);
    let bad = [
        "\"WHISPER-SMALL-Q5_K_M.GGUF\"",
        "\"notes.txt\"",
        "\"..\\\\x.gguf\"",
        "\"NUL.gguf\"",
    ];
    for to in bad {
        let refused = edits(&[(&left, to)]);
        assert!(matches!(refused, Err(TableError::Left(_))), "{to}");
    }
}

#[test]
fn a_duplicate_or_odd_id_is_refused() {
    let small = "id = \"whisper-small-q5km\"";
    let twice = edits(&[("id = \"whisper-turbo-q5km\"", small)]);
    assert!(matches!(twice, Err(TableError::Id(id)) if id == "whisper-small-q5km"));
    let odd = edits(&[(small, "id = \"Whisper Small\"")]);
    assert!(matches!(odd, Err(TableError::Id(_))));
}

#[test]
fn an_order_that_breaks_a_rule_is_refused() {
    let en = |why| Some(("en".to_owned(), why));
    let short = "\"cohere-2-nano-q8\", \"parakeet-v3-q8\"";
    assert_eq!(order_err(&[(EN, short)]), en(OrderError::Missing));
    let gone = format!("\"gone-q8\", {EN}");
    assert_eq!(order_err(&[(EN, &gone)]), en(OrderError::Unknown));
    let twice = format!("\"parakeet-v3-q8\", {EN}");
    assert_eq!(order_err(&[(EN, &twice)]), en(OrderError::Twice));
    let ar = "lang = \"ar\"\ntested = 2026-11-14\nmodels = [\n";
    let stranger = format!("{ar}    \"canary-v2-q8\",");
    let ar_err = Some(("ar".to_owned(), OrderError::Stranger));
    assert_eq!(order_err(&[(ar, &stranger)]), ar_err);
    assert_eq!(
        order_err(&[("lang = \"fr\"", "lang = \"en\"")]),
        en(OrderError::Lang)
    );
}

#[test]
fn a_general_order_that_misses_a_row_or_names_one_twice_is_refused() {
    let ids = general_ids();
    assert_eq!(with_general(&ids).map(|t| t.rows().len()), Ok(11));
    let err = |why| Err(TableError::General(why));
    assert_eq!(with_general(&ids[1..]), err(OrderError::Missing));
    let twice = [&ids[..], &ids[..1]].concat();
    assert_eq!(with_general(&twice), err(OrderError::Twice));
}

#[test]
fn any_row_may_head_an_order_nemotron_too() {
    let tail = format!("\"{NEMOTRON}\",\n]");
    let head = EN.replace(HEAD, NEMOTRON);
    let en = edits(&[(EN, &head), (&tail, &format!("\"{HEAD}\",\n]"))]).unwrap();
    assert_eq!(en.default_for("en").map(|r| r.id.as_str()), Some(NEMOTRON));
    let mut ids = general_ids();
    ids.retain(|id| *id != NEMOTRON);
    ids.insert(0, NEMOTRON);
    let general = with_general(&ids).unwrap();
    let led = |lang: &str| general.default_for(lang).map(|r| r.id.clone());
    assert_eq!(
        led("de").as_deref(),
        Some(NEMOTRON),
        "a language without a list"
    );
    let (ar, own) = (general.order("ar"), shipped().order("ar"));
    let listed = |r: &Ranked<'_>| r.rows.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
    assert!(!ar.untested, "Arabic keeps its list");
    assert_eq!(
        listed(&ar),
        listed(&own),
        "its whole order, not the general one"
    );
}

#[test]
fn a_row_that_still_says_whether_it_leads_is_refused() {
    assert!(!TEXT.contains("\nlead ="), "every row may lead");
    let live = "live = false\n";
    let lead = format!("{live}lead = true\n");
    assert!(matches!(edits(&[(live, &lead)]), Err(TableError::Parse(_))));
}
