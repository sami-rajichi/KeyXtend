//! A row on a sub-page that holds rows, as About does, and a row that only says something.

use super::*;

#[test]
fn a_row_sits_on_the_sections_own_page_or_on_a_sub_page_that_holds_rows() {
    let own = row(&kind_with("switch", ""));
    assert_eq!(own.sub, None);
    let about = row(&kind_with("switch", "sub = \"about\""));
    assert_eq!(about.sub, Some(SubPage::About));
    assert_eq!(about.section, Section::Look, "its texts' section stays");
}

#[test]
fn a_row_on_a_sub_page_that_draws_its_own_parts_or_on_the_advanced_page_too_is_refused() {
    for sub in SubPage::ALL.iter().filter(|s| !s.holds_rows()) {
        let name = serde_json::to_value(sub).unwrap();
        let why = refusal(&kind_with("switch", &format!("sub = {name}")));
        assert!(why.contains(name.as_str().unwrap()), "{why}");
    }
    let why = refusal(&kind_with("switch", "sub = \"about\"\nadvanced = true"));
    assert!(why.contains("advanced"), "{why}");
    let _ = refusal(&kind_with("switch", "sub = \"secrets\""));
}

/// The way back from a sub-page leads to its section, so none opens from another.
#[test]
fn a_row_on_a_sub_page_opens_no_other_one() {
    for (kind, opens) in [("page", "features"), ("list", "apps")] {
        let rest = format!("opens = \"{opens}\"\nsub = \"about\"");
        let why = refusal(&kind_with(kind, &rest));
        assert!(why.contains(&format!("a {kind} row")), "{why}");
    }
}

#[test]
fn a_text_row_only_says_something_so_it_takes_no_field_of_a_control() {
    let said = row(&kind_with("text", ""));
    assert_eq!((said.control, said.style), (Control::Text, None));
    for field in ["action = \"backup\"", "opens = \"about\"", "choices = [1]"] {
        let why = refusal(&kind_with("text", field));
        assert!(why.contains("a text row"), "{field}: {why}");
    }
}
