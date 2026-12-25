//! The page as a whole: one element per id, links to places that exist, and the limit.

use super::{Kit, page};

const AT: &str = "pages/10-one.html, line 5";

#[test]
fn two_elements_with_one_id_are_refused() {
    page("<p id=\"a\">{{ title }}</p>").refused(AT, "two elements have the id a");
    let once = "<p id=\"{{ $lang }}-a\">{{ title }}</p>";
    assert!(page(once).make().is_ok());
    page(&format!("{once}{once}")).refused(AT, "two elements have the id");
    page("<p id=\"\">{{ title }}</p>").refused(AT, "is no id");
    page("<p id=\"a b\">{{ title }}</p>").refused(AT, "is no id");
}

#[test]
fn a_link_to_no_place_is_refused() {
    let bad = [
        "<a href=\"#none\">{{ title }}</a>",
        "<a href=\"#\">{{ title }}</a>",
        "<p aria-labelledby=\"en none\">{{ title }}</p>",
        "<label for=\"none\">{{ title }}</label>",
    ];
    for body in bad {
        page(body).refused(AT, "no element has the id");
    }
    assert!(page("<a href=\"#fr\">{{ title }}</a>").make().is_ok());
}

#[test]
fn a_page_over_its_limit_is_refused() {
    let kit = Kit::new();
    let long = format!("// {}\n", "a".repeat(1_000_000));
    kit.put("site/scripts/10-a.js", &long);
    let faults = kit.make().unwrap_err();
    assert_eq!(faults, ["out/index.html: 2 MB is over the limit of 1 MB"]);
}
