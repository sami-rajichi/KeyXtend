//! The one order: the app's languages first, then the keyboard's other layouts in its order, then the rest of the list,
//! each once; only the keyboard's own are marked, and a layout the list lacks is skipped.

use super::*;

/// An offer of `value`, named by itself.
fn offer(value: &str) -> Offer {
    Offer {
        value: value.to_owned(),
        name: value.to_uppercase(),
    }
}

/// A list in the table's order, the app's languages in the middle of it.
fn list() -> Vec<Offer> {
    ["de", "ar", "es", "en", "ru", "fr", "zh", "tr"]
        .map(offer)
        .to_vec()
}

/// The values of `ordered`, and the ones marked as the keyboard's.
fn values<'a>(ordered: &[Ordered<'a>]) -> (Vec<&'a str>, Vec<&'a str>) {
    let all = ordered.iter().map(|o| o.offer.value.as_str()).collect();
    let yours = ordered
        .iter()
        .filter(|o| o.yours)
        .map(|o| o.offer.value.as_str())
        .collect();
    (all, yours)
}

#[test]
fn the_apps_languages_lead_then_the_keyboards_others_in_its_order_then_the_rest() {
    let list = list();
    let layouts = ["tr-TR", "en-US", "zh", "ar"].map(str::to_owned);
    let (all, yours) = values(&ordered(&list, &layouts));
    assert_eq!(all, ["en", "fr", "ar", "tr", "zh", "de", "es", "ru"]);
    assert_eq!(yours, ["en", "ar", "tr", "zh"], "only the keyboard's own");
}

#[test]
fn a_layout_the_list_lacks_is_skipped_and_none_shows_twice() {
    let list = list();
    let layouts = ["xx", "FR-ca", "fr", "kk"].map(str::to_owned);
    let (all, yours) = values(&ordered(&list, &layouts));
    assert_eq!(all, ["en", "fr", "ar", "de", "es", "ru", "zh", "tr"]);
    assert_eq!(yours, ["fr"]);
}

#[test]
fn with_no_layouts_or_no_list_the_order_is_the_apps_languages_then_the_list() {
    let list = list();
    let (all, yours) = values(&ordered(&list, &[]));
    assert_eq!(all, ["en", "fr", "ar", "de", "es", "ru", "zh", "tr"]);
    assert!(yours.is_empty());
    assert!(ordered(&[], &["en".to_owned()]).is_empty());
}
