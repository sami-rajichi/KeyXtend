//! Names of the app's keys and pages in a text: each leads to the page that shows the way there, or stops the build.

use super::Kit;

const AT: &str = "pages/10-one.html, line 5";
/// Two pages of a lesson and one of another.
const PAGES: &str = "<section data-page=\"hold\" id=\"{{ $lang }}-hold\"><p>{{ more }}</p></section>\
    <section data-page=\"hold-try\" data-with=\"hold\"><p>{{ more }}</p></section>\
    <section data-page=\"other\"><p>{{ more }}</p></section>";
const WAYS: &str = "label-hold = \"hold\"\n";

/// A site that names a key of the app on `body`, with `ways` as its table.
fn site(ways: &str, body: &str) -> Kit {
    let kit = Kit::new();
    kit.words("label =\n    .hold = Hold it\n");
    kit.text("more = Click { $app-label-hold } now.\n", body);
    kit.put("site/ways.toml", ways);
    kit
}

#[test]
fn a_name_leads_to_its_page_in_its_language_and_is_bold_there() {
    let made = site(WAYS, PAGES).make().unwrap();
    for want in [
        "id=\"en-hold\"><p>Click <b>Hold it</b> now.</p>",
        "data-with=\"hold\"><p>Click <b>Hold it</b> now.</p>",
        "\"other\"><p>Click <a class=\"way\" href=\"#en-hold\">Hold it</a> now.</p>",
        "Click <a class=\"way\" href=\"#fr-hold\">Hold it</a> now.</p>",
    ] {
        assert!(made.contains(want), "{want} in {made}");
    }
}

#[test]
fn a_name_is_only_words_in_a_heading_a_link_a_mark_and_an_attribute() {
    let page = |body: &str| format!("{PAGES}{body}");
    for (body, want) in [
        ("<h2>{{ more }}</h2>", "<h2>Click Hold it now.</h2>"),
        (
            "<a href=\"#en\">{{ more }}</a>",
            "\"#en\">Click Hold it now.</a>",
        ),
        (
            "<p title=\"{{ more }}\">{{ title }}</p>",
            "title=\"Click Hold it now.\"",
        ),
    ] {
        let made = site(WAYS, &page(body)).make().unwrap();
        assert!(made.contains(want), "{want} in {made}");
    }
    let kit = site(WAYS, &page("<p>{{ bold }}</p>"));
    kit.text(
        "more = { $app-label-hold }\nbold = <b>{ $app-label-hold }</b>\n",
        &page("<p>{{ bold }}</p>"),
    );
    let made = kit.make().unwrap();
    assert!(made.contains("<p><strong>Hold it</strong></p>"), "{made}");
}

#[test]
fn a_name_that_stands_alone_on_the_page_leads_there_too() {
    let body = format!("{PAGES}<p>{{{{ $app-label-hold }}}}</p>");
    let made = site(WAYS, &body).make().unwrap();
    let want = "<p><a class=\"way\" href=\"#en-hold\">Hold it</a></p>";
    assert!(made.contains(want), "{made}");
}

#[test]
fn a_name_that_leads_nowhere_is_refused() {
    site("", PAGES).refused(AT, "the app's label-hold leads nowhere; site/ways.toml");
    site("", "<h2>{{ more }}</h2>").refused(AT, "label-hold leads nowhere");
    site("label-hold = \"none\"\n", PAGES).tells(AT, "no element has the id en-none");
}

#[test]
fn a_name_alone_in_a_heading_or_in_an_attribute_must_lead_somewhere_too() {
    for body in [
        "<h2>{{ more }}</h2>",
        "<p title=\"{{ more }}\">{{ title }}</p>",
        "<p title=\"{{ $app-label-hold }}\">{{ title }}</p>{{ more }}",
    ] {
        site("", body).tells(AT, "label-hold leads nowhere");
        site("label-hold = \"none\"\n", body).tells(AT, "no element has the id en-none");
    }
}

#[test]
fn a_way_no_text_names_and_a_table_that_does_not_read_are_refused() {
    let more = format!("{WAYS}label-old = \"hold\"\n");
    site(&more, PAGES).refused("ways.toml", "label-old is named by no text");
    site("label-hold = 1\n", PAGES).tells("ways.toml", "did not read");
}
