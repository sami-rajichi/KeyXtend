//! Tests of the template reader.

use super::*;

/// The pieces of `text`, without their lines.
fn pieces(text: &str) -> Vec<Piece> {
    read(text).unwrap().into_iter().map(|t| t.piece).collect()
}

/// An opening tag with attributes on line 1.
fn tag(name: &str, attrs: &[(&str, Option<&str>)]) -> Piece {
    let attr = |(name, value): &(&str, Option<&str>)| Attr {
        name: (*name).to_owned(),
        value: value.map(str::to_owned),
        line: 1,
    };
    Piece::Open {
        name: name.to_owned(),
        attrs: attrs.iter().map(attr).collect(),
        whole: false,
    }
}

#[test]
fn a_template_reads_into_its_pieces() {
    let got = pieces("<p class=\"a\" hidden>{{ x }}<!-- note --><br></p>");
    let want = vec![
        tag("p", &[("class", Some("a")), ("hidden", None)]),
        Piece::Words("{{ x }}".into()),
        tag("br", &[]),
        Piece::Close("p".into()),
    ];
    assert_eq!(got, want);
}

#[test]
fn a_drawings_elements_keep_their_capitals_and_may_end_at_once() {
    let got = pieces("<svg><linearGradient/></svg><svg/>");
    let whole = |name: &str| Piece::Open {
        name: name.into(),
        attrs: Vec::new(),
        whole: true,
    };
    let end = Piece::Close("svg".into());
    let want = [tag("svg", &[]), whole("linearGradient"), end, whole("svg")];
    assert_eq!(got, want);
}

#[test]
fn a_script_holds_data_and_not_tags() {
    let got = pieces("<script type=\"application/json\">{\"a\": \"<p>\"}</script>");
    assert_eq!(got[1], Piece::Data("{\"a\": \"<p>\"}".into()));
    assert_eq!(got[2], Piece::Close("script".into()));
}

#[test]
fn each_piece_knows_its_line() {
    let tokens = read("<!DOCTYPE html>\n<p\n  id=\"a\">\n</p>").unwrap();
    let lines: Vec<usize> = tokens.iter().map(|t| t.line).collect();
    assert_eq!(lines, [1, 1, 2, 3, 4]);
    let Piece::Open { attrs, .. } = &tokens[2].piece else {
        panic!("{tokens:?}")
    };
    assert_eq!(attrs[0].line, 3);
}

#[test]
fn a_template_that_does_not_read_is_refused_by_its_line() {
    let bad = [
        ("<p>\n<b></p>", 2),
        ("<p>", 1),
        ("\n</p>", 2),
        ("<P></P>", 1),
        ("a < b", 1),
        ("<p class=a></p>", 1),
        ("<p class='a'></p>", 1),
        ("<p class=\"a></p>", 1),
        ("<!-- never", 1),
        ("<!ELEMENT a>", 1),
        ("<br/>", 1),
        ("<p>\n<path/></p>", 2),
        ("<svg><Path/></svg>", 1),
        ("<script>1", 1),
        ("</p", 1),
    ];
    for (text, line) in bad {
        assert_eq!(read(text).map_err(|e| e.0), Err(line), "{text}");
    }
}
