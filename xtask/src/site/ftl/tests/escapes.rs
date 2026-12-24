//! Escapes cut short in a quoted text. The parser cuts the file inside an accented or Arabic letter there and panics, so
//! each is refused before it, by its line; the same signs in plain words, choices and comments stay.

use fluent_syntax::parser::parse_runtime;
use proptest::prelude::*;

use super::super::escapes::mend;
use super::*;

/// Files with an escape cut short, its line, and what is said of it.
const CUT: [(&str, usize, &str); 14] = [
    ("a = {\"\\u41é\nb = B\n", 1, "\\u needs 4"),
    ("a = {\"\\u41é\"}\n", 1, "\\u needs 4"),
    ("a = {\"\\uض\"}\n", 1, "\\u needs 4"),
    ("a = {\"\\u062寒\"}\n", 1, "\\u needs 4"),
    ("a = {\"\\U1F60ض\"}\n", 1, "\\U needs 6"),
    ("a = {\"\\U1F600\"}\n", 1, "\\U needs 6"),
    ("a = {\"\\u41", 1, "\\u needs 4"),
    ("a = {\"\\U", 1, "\\U needs 6"),
    ("a = {\"\\u41\nb = B\n", 1, "\\u needs 4"),
    ("a = {\"\\\\\\u41é\"}\n", 1, "\\u needs 4"),
    (
        "# é\na =\n    .b = {\"b\"},\n        {\"\\u41é\"}\n",
        4,
        "\\u needs 4",
    ),
    (
        "a = { $b ->\n    [c] \"\\u41é\"\n   *[d] {\"\\u41é\"}\n }\n",
        3,
        "\\u needs 4",
    ),
    (
        "a = { F({ $b ->\n   *[c] C\n }, \"\\u41é\") }\n",
        3,
        "\\u needs 4",
    ),
    ("a = {\"x\nb = 5\" {\"\\u41é\"}\n", 2, "\\u needs 4"),
];

#[test]
fn an_escape_cut_short_is_refused_by_its_line() {
    let told = |body: &str| std::panic::catch_unwind(|| read(body, true));
    let mut missed = Vec::new();
    for (body, line, why) in CUT {
        let first = told(body).map(|r| r.into_iter().find_map(Result::err));
        match first {
            Ok(Some((at, said))) if at == line && said.contains(why) => {}
            Ok(other) => missed.push(format!("{body:?}: {other:?}")),
            Err(_) => missed.push(format!("{body:?}: panics")),
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// `file` with each letter of its own that follows an escape cut short, anywhere, as signs the parser can cut at. Else
/// it reads the same, so it tells whether a file is good.
fn cuttable(file: &str) -> String {
    let mut out = file.to_owned();
    for (kind, needs) in [("\\u", 4), ("\\U", 6)] {
        for (at, _) in file.match_indices(kind) {
            let after = &file[at + kind.len()..];
            let digits = after.chars().take(needs);
            let digits = digits.take_while(char::is_ascii_hexdigit).count();
            let next = after[digits..].chars().next().filter(|c| !c.is_ascii());
            if let Some(next) = next.filter(|_| digits < needs) {
                let from = at + kind.len() + digits;
                let signs = "?".repeat(next.len_utf8());
                out.replace_range(from..from + next.len_utf8(), &signs);
            }
        }
    }
    out
}

/// A quoted text, one in eight times with an escape that may be cut short.
fn quoted() -> impl Strategy<Value = String> {
    let good = [
        "a",
        "é",
        "{",
        "}",
        "]",
        "[",
        "*",
        "\\\\",
        "\\\"",
        "\\u0636",
        "\\U01F600",
    ];
    let cut = ["\\u41é", "\\U1ض", "\\\\u41é", "\\u"];
    let good = prop::collection::vec(prop::sample::select(good.to_vec()), 0..4);
    let good = good.prop_map(|q| q.concat());
    let cut = prop::sample::select(cut.to_vec()).prop_map(str::to_owned);
    prop_oneof![7 => good, 1 => cut].prop_map(|q| format!("\"{q}\""))
}

/// A text with quoted ones, choices and calls inside each other, most of which read.
fn pattern() -> impl Strategy<Value = String> {
    let words = [
        "word ",
        "\" ",
        "\\u41é ",
        "\"\\u41é\" ",
        "\\ ",
        "] ",
        "[x] ",
        "x\n    y ",
        "-> ",
        "{ $f }",
    ];
    let words = prop::sample::select(words.to_vec()).prop_map(str::to_owned);
    let place = quoted().prop_map(|q| format!("{{ {q} }}"));
    prop_oneof![words, place].prop_recursive(3, 20, 3, |inner| {
        let many = prop::collection::vec(inner, 1..4).prop_map(|p| p.concat());
        let choice = (many.clone(), many.clone())
            .prop_map(|(a, b)| format!("{{ $f ->\n    [a] {a}\n   *[b]\n        {b}\n    }}"));
        let call = (choice.clone(), quoted()).prop_map(|(c, q)| format!("{{ F({c}, {q}) }}"));
        prop_oneof![4 => many, 4 => choice, 2 => call]
    })
}

/// A file of such texts, sometimes with one of its signs lost, as a slip of the hand would.
fn file() -> impl Strategy<Value = String> {
    let slip = prop::option::of(any::<prop::sample::Index>());
    (pattern(), pattern(), pattern(), slip).prop_map(|(a, b, c, slip)| {
        let file =
            format!("a = {a}\n# {{\"\\u41é\nb =\n    .c = {b}\n    .d =\n        {c}\n-e = E\n");
        let lost = slip.map(|s| s.index(file.chars().count()));
        let kept = file.chars().enumerate().filter(|(at, _)| Some(*at) != lost);
        kept.map(|(_, c)| c).collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]
    #[test]
    fn no_escape_reaches_the_parser_cut_short_and_no_good_file_is_refused(file in file()) {
        let reads = parse_runtime(cuttable(&file)).is_ok();
        let cut = mend(&file).1;
        prop_assert!(!reads || cut.is_empty(), "{:?}: {:?}", file, cut);
        // The parser would panic here on one that was missed.
        let told = read(&file, false).into_iter().filter_map(Result::err).count();
        prop_assert!(told >= cut.len());
    }
}
