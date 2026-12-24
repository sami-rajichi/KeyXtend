//! Tests of G8's churn rounds: what counts as a pop-up, the bubble swap, the list skip and the hover counts; `setlook`
//! tests the theme cycle.

use super::*;

#[test]
fn a_pop_up_counts_by_a_window_new_since_the_step_began_not_by_how_many_show() {
    let base: HashSet<isize> = [1, 2, 3].into();
    assert!(!any_new(&base, &[1, 2, 3]), "nothing new");
    assert!(!any_new(&base, &[1, 2]), "a banner that hid is no pop-up");
    assert!(
        any_new(&base, &[1, 2, 9]),
        "a tip that showed as a banner hid"
    );
}

#[test]
fn a_minimise_counts_a_swap_or_a_miss_and_stops_with_its_cause_when_no_bubble_showed() {
    assert_eq!(
        swapped(false, true),
        Ok(true),
        "the bubble took the keyboard's place"
    );
    assert_eq!(swapped(true, true), Ok(false), "a slow hide is a miss");
    for keyboard in [true, false] {
        let e = swapped(keyboard, false).expect_err("nothing to press back");
        assert!(
            e.contains("no bubble") && e.contains("churn_settle_ms"),
            "{e}"
        );
    }
}

#[test]
fn the_list_step_runs_only_in_the_list_design_with_two_layouts_and_says_why_not() {
    assert_eq!(skip_list(LangKey::List, 2), None);
    let one = skip_list(LangKey::List, 1).expect("one layout opens no list");
    assert!(one.contains("one layout"), "{one}");
    let carousel = skip_list(LangKey::Carousel, 3).expect("the Carousel has no list");
    assert!(carousel.contains("not the List design"), "{carousel}");
}

#[test]
fn each_hover_counts_toward_the_total_as_before_and_toward_its_own_key() {
    let mut seen = Seen::default();
    let hit = Hover {
        hit: true,
        shown_ms: Some(520),
    };
    let hid = Hover {
        hit: false,
        shown_ms: Some(510),
    };
    seen.tip(0, hit);
    seen.tip(2, hid);
    seen.tip(0, hit);
    assert_eq!(seen.tips, 2, "only a tip showing at the rest's end counts");
    let ids = ["bksp", "enter", "shift"].map(String::from);
    let counts: Vec<_> = seen
        .keys
        .report(&ids)
        .iter()
        .map(|k| (k.hits, k.hid))
        .collect();
    assert_eq!(counts, [(2, 0), (0, 0), (0, 1)]);
}
