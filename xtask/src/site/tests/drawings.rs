//! Drawings inside a page: shapes, gradients and repeated parts, with nothing that runs, loads or is typed.

use super::page;

const AT: &str = "pages/10-one.html, line 5";

#[test]
fn a_drawing_stands_in_the_page_as_it_is_written() {
    let drawing = "<svg viewBox=\"0 0 8 8\" role=\"img\" aria-label=\"{{ dot }}\"><defs>\
        <linearGradient id=\"{{ $lang }}-shine\"><stop offset=\"0\" stop-color=\"#fff\"/></linearGradient>\
        <symbol id=\"{{ $lang }}-cap\"><path fill=\"url(#{{ $lang }}-shine)\" d=\"M8 0H3.2-1\"/></symbol></defs>\
        <g transform=\"translate(1, 2)\"><use href=\"#{{ $lang }}-cap\"/></g></svg>";
    let made = page(drawing).make().unwrap();
    let want = "<symbol id=\"en-cap\"><path fill=\"url(#en-shine)\" d=\"M8 0H3.2-1\"/></symbol></defs>\
                <g transform=\"translate(1, 2)\"><use href=\"#en-cap\"/></g></svg>";
    assert!(made.contains(want), "{made}");
    assert!(made.contains("<linearGradient id=\"ar-shine\">"), "{made}");
}

#[test]
fn a_drawing_that_runs_loads_or_says_something_is_refused() {
    let place = "a place in the same page";
    let bad = [
        ("<script></script>", "may not stand here"),
        ("<foreignObject></foreignObject>", "may not stand here"),
        ("<image/>", "may not stand here"),
        ("<animate/>", "may not stand here"),
        ("<lineargradient/>", "may not stand here"),
        ("<p></p>", "may not stand here"),
        ("<path onclick=\"a()\"/>", "onclick may not stand on"),
        ("<path style=\"fill: red\"/>", "style may not stand on"),
        ("<path href=\"#en\"/>", "href may not stand on"),
        ("<use href=\"//host/a.svg#b\"/>", place),
        ("<use href=\"{{ $website }}\"/>", place),
        ("<path fill=\"url(//host/a.svg#b)\"/>", place),
        ("<path fill=\"url(#none)\"/>", "no element has the id none"),
        ("<use href=\"#none\"/>", "no element has the id none"),
        ("<g>Hello</g>", "is typed here"),
        ("<title>Hello</title>", "is typed here"),
    ];
    for (body, why) in bad {
        page(&format!("<svg>{body}</svg>")).refused(AT, why);
    }
    page("<path/>").refused(AT, "only an element of a drawing");
    page("<path></path>").refused(AT, "<path> may not stand here");
    page("<p viewBox=\"0 0 8 8\">{{ title }}</p>").refused(AT, "viewBox may not stand on");
}

#[test]
fn an_id_that_holds_a_second_address_is_refused() {
    page(
        "<svg><mask id=\"{{ $lang }}-a),url(//host/a.svg#b\"></mask>\
         <path mask=\"url(#{{ $lang }}-a),url(//host/a.svg#b)\"/></svg>",
    )
    .tells(AT, "is no id");
    for id in ["", "a b", "a.b", "é"] {
        page(&format!(
            "<p id=\"{id}{{{{ $lang }}}}.\">{{{{ title }}}}</p>"
        ))
        .refused(AT, "is no id");
    }
}
