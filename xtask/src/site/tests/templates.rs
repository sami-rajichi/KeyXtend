//! Templates that stop a build: typed words, unknown elements and attributes, handlers, and a place left open.

use super::{Kit, page};

/// Where the added part of the page stands.
const AT: &str = "pages/10-one.html, line 5";

#[test]
fn words_typed_in_a_template_are_refused() {
    let typed = [
        "<p>Hello</p>",
        "<p>{{ title }}: 1.5</p>",
        "<p>&nbsp;</p>",
        "<p title=\"Hello\">{{ title }}</p>",
        "<p aria-label=\"{{ title }} 2\">{{ title }}</p>",
        "<p data-say=\"Two words\">{{ title }}</p>",
        "<script type=\"application/json\">{\"say\": \"Two words\"}</script>",
    ];
    for body in typed {
        page(body).refused(AT, "is typed here");
    }
}

#[test]
fn an_attribute_that_needs_a_value_is_refused_without_one() {
    page("<p title>{{ title }}</p>").refused(AT, "title needs its description");
    page("<p id>{{ title }}</p>").refused(AT, "id needs a value");
    page("<a href>{{ title }}</a>").refused(AT, "href needs a value");
    assert!(page("<p hidden data-a>{{ title }}</p>").make().is_ok());
}

#[test]
fn an_element_or_attribute_off_the_list_is_refused() {
    let bad = [
        "<iframe></iframe>",
        "<form></form>",
        "<object></object>",
        "<style></style>",
        "<title></title>",
        "<p onclick=\"a()\">{{ title }}</p>",
        "<p style=\"color: red\">{{ title }}</p>",
        "<a ping=\"#en\" href=\"#en\">{{ title }}</a>",
        "<img src=\"{{ @picture dot.svg }}\" alt=\"{{ dot }}\" srcset=\"{{ title }}\">",
        "<script>let a = 1;</script>",
        "<script type=\"module\"></script>",
    ];
    for body in bad {
        page(body).refused(AT, "may not");
    }
}

#[test]
fn a_place_left_over_is_refused() {
    let cases = [
        ("<p>{{ title</p>", "has no }}"),
        ("<p>title }}</p>", "is typed here"),
        ("<p>{ $version }</p>", "is typed here"),
        ("<p class=\"{ $lang }\">{{ title }}</p>", "is left over"),
        ("<p>{{ @pages }}</p>", "stand alone"),
        ("<p>{{ @loop }}</p>", "names no text"),
        ("<p>{{ @picture dot.svg }}</p>", "stands in the src"),
    ];
    for (body, why) in cases {
        page(body).refused(AT, why);
    }
    for (file, body) in [
        ("styles/10-a.css", "p { color: {{ red }} }"),
        ("scripts/10-a.js", "let a = {{ b }};"),
    ] {
        let kit = Kit::new();
        kit.put(&format!("site/{file}"), body);
        kit.refused(&format!("{file}, line 1"), "left over");
    }
}

#[test]
fn data_that_is_no_json_is_refused() {
    page("<script type=\"application/json\">{a: {{ title }}}</script>").refused(AT, "is no JSON");
}

#[test]
fn a_shell_without_its_parts_is_refused() {
    let whole = std::fs::read_to_string(Kit::new().path("site/shell.html")).unwrap();
    let pages = "needs {{ @pages }} between";
    let cuts = [
        ("{{ @pages }}", pages),
        ("{{ @end }}", pages),
        (
            "<head>\n<title>{{ title }}</title>\n</head>\n",
            "needs one <head>",
        ),
        ("<!DOCTYPE html>\n", "must start with <!DOCTYPE html>"),
    ];
    for (cut, why) in cuts {
        let kit = Kit::new();
        kit.put("site/shell.html", whole.replace(cut, ""));
        kit.refused("shell.html", why);
    }
    let kit = Kit::new();
    kit.put("site/shell.html", whole.replace("body>", "main>"));
    kit.refused("shell.html", "needs one <body>");
    page("<!DOCTYPE html>").refused(AT, "only the shell declares its kind");
}

#[test]
fn a_site_without_its_shell_or_any_page_is_refused() {
    let kit = Kit::new();
    kit.cut("site/shell.html");
    kit.refused("shell.html", "is missing");
    let kit = Kit::new();
    kit.cut("site/pages/10-one.html");
    kit.refused("pages", "holds no page");
}

#[test]
fn a_file_the_site_does_not_use_is_refused() {
    let kit = Kit::new();
    kit.put("site/notes.txt", "x");
    kit.refused("notes.txt", "is no file the site is made from");
    let kit = Kit::new();
    kit.put("site/text/de.ftl", "a = b\n");
    kit.refused("text/de.ftl", "is in a language");
}
