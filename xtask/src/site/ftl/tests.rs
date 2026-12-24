//! Tests of the Fluent reader, on small files and against the crate the app uses.

mod escapes;
mod real;

use super::fill::{Fact, one_line, plain, write};
use super::*;

/// The one text of the file `a = raw`, read with the site's marks.
fn one(raw: &str) -> Result<Vec<Part>, String> {
    let mut read = read(&format!("a = {raw}\n"), true).into_iter();
    let first = read.next().expect("a text or its fault");
    assert!(read.next().is_none(), "{raw}");
    first.map(|e| e.parts).map_err(|(_, why)| why)
}

/// `raw` in English with the number `count` as `$form` and the words `$name`, and one text.
fn said(raw: &str, count: Option<u128>) -> Result<String, String> {
    let fact = |name: &str| match name {
        "form" => Ok(Fact::Number(count)),
        "name" => Ok(Fact::Words("two".to_owned())),
        _ => Err(format!("no {name}")),
    };
    let text = |id: &str| match id {
        "-app" => Ok(vec![fill::Bit::Words("KeyXtend".to_owned())]),
        _ => Err(format!("no {id}")),
    };
    Ok(plain(&write(&one(raw)?, "en", &fact, &text)?).unwrap())
}

#[test]
fn a_file_gives_each_text_its_id_and_line() {
    let body = "### Notes\n-app = K\n\n# One.\na = A\ngroup =\n    .b = B\n    .c-d =\n        C\n        goes on\n";
    let got: Vec<_> = read(body, true).into_iter().map(Result::unwrap).collect();
    let lines: Vec<_> = got.iter().map(|e| (e.id.as_str(), e.line)).collect();
    assert_eq!(
        lines,
        [("-app", 2), ("a", 5), ("group.b", 7), ("group.c-d", 8)]
    );
    let words = |w: &str| Part::Words(w.to_owned());
    assert_eq!(got[3].parts, [words("C\n"), words("goes on")]);
}

#[test]
fn a_line_that_does_not_read_is_refused_by_its_number() {
    let bad = [
        ("a = A\nno text here\n", 2),
        ("    .b = B\n", 1),
        ("1a = A\n", 1),
        ("a =\nb = B\n", 1),
        ("a = A\nb =\n", 2),
        ("a = A\n    * b\n", 2),
        ("a = A\n    [b]\n", 2),
        ("a = A\n\tb\n", 2),
        ("a = A\n# note\n    b\n", 3),
        ("-a = A\n    .b = B\n", 2),
        ("a = A\nb = { $c\n", 3),
    ];
    for (body, line) in bad {
        let found: Vec<_> = read(body, true)
            .into_iter()
            .filter_map(Result::err)
            .collect();
        assert_eq!(
            found.first().map(|(at, _)| *at),
            Some(line),
            "{body:?}: {found:?}"
        );
    }
}

#[test]
fn a_text_is_written_with_its_facts_texts_and_quoted_words() {
    let got = said(
        r#"{ -app } waits {$form}{"\u202F"}s, {"{ \"so\" }"}"#,
        Some(15),
    );
    assert_eq!(got.unwrap(), "KeyXtend waits 15\u{202F}s, { \"so\" }");
}

#[test]
fn a_choice_takes_the_line_of_its_number_word_or_form() {
    let raw = "{ $form ->\n    [0] none\n    [one] one day\n   *[other] { $form } days\n } left";
    for (n, want) in [(0, "none left"), (1, "one day left"), (5, "5 days left")] {
        assert_eq!(said(raw, Some(n)).unwrap(), want);
    }
    let fraction = "{ $form ->\n    [one] A\n   *[other] B\n }";
    assert_eq!(said(fraction, None).unwrap(), "B");
    let words = "{ $name ->\n    [one-two] A\n   *[x] B\n    [three] C\n }";
    assert_eq!(said(words, None).unwrap(), "B");
}

#[test]
fn a_choice_by_words_takes_no_number_and_no_plural_word() {
    for key in ["one", "few", "0"] {
        let raw = format!("{{ $name ->\n    [{key}] A\n   *[other] B\n }}");
        assert!(said(&raw, None).is_err(), "{key}");
    }
}

#[test]
fn marks_read_as_parts() {
    use super::marks::{Kind, Mark};
    let open = |kind, name: &str| {
        Part::Open(Mark {
            kind,
            name: name.to_owned(),
        })
    };
    let words = |w: &str| Part::Words(w.to_owned());
    let got = one("Press <key>Shift</key>, <a name=\"more\"><</a>.").unwrap();
    let want = [
        words("Press "),
        open(Kind::Key, ""),
        words("Shift"),
        Part::Close(Kind::Key),
        words(", "),
        open(Kind::Link, "more"),
        words("<"),
        Part::Close(Kind::Link),
        words("."),
    ];
    assert_eq!(got, want);
    assert_eq!(one("{\"<b>\"}").unwrap(), [Part::Quoted("<b>".into())]);
}

#[test]
fn any_other_markup_is_refused() {
    for bad in [
        "<b>a",
        "a</b>",
        "<b><key>a</key></b>",
        "<b>a</key>",
        "<b>a</b",
        "<i>a</i>",
        "<b class=\"a\">b</b>",
        "<a>b</a>",
        "<a name=\"\">b</a>",
        "<a name=\"{ $name }\">b</a>",
        "<a href=\"a\">b</a>",
        "<b>{ $name ->\n    [a] <key>a</key>\n   *[b] b\n }</b>",
        "<b>{ $name ->\n    [a] a</b>\n   *[b] b</b>\n }",
        "&nbsp;",
        "&#160;",
    ] {
        assert!(one(bad).is_err(), "{bad}");
    }
}

#[test]
fn several_lines_read_as_one() {
    let cases = [
        ("One\n  two", "One two"),
        ("One\n\n\ntwo", "One two"),
        ("One\n", "One "),
        ("\ntwo", " two"),
        ("One \n\u{a0}two", "One \u{a0}two"),
    ];
    for (text, want) in cases {
        assert_eq!(one_line(text), want, "{text:?}");
    }
}
