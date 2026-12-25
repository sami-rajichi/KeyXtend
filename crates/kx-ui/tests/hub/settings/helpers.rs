//! The sub-pages' helpers: tick order (edge 10) and list edits with their refusals (edge 12).

use kx_ui::Ticks;
use kx_ui::settings_lists::{Limit, Refusal, add, items, limit, remove, value};
use toml::Value;

#[test]
fn ticks_number_in_order_and_an_untick_moves_the_later_ones_up() {
    let mut ticks = Ticks::default();
    assert!(!ticks.can_save(), "edge 10: Save order dims with no ticks");
    for id in ["copy", "paste", "undo"] {
        assert!(ticks.click(id));
    }
    assert_eq!(ticks.number(&"undo"), Some(3));
    assert!(!ticks.click("copy"), "a second click unticks");
    assert_eq!(ticks.number(&"copy"), None);
    assert_eq!(
        (ticks.number(&"paste"), ticks.number(&"undo")),
        (Some(1), Some(2))
    );
    assert_eq!(ticks.count(), 2);
    assert!(ticks.can_save());
    ticks.clear();
    assert!(ticks.ticked().is_empty() && !ticks.can_save());
}

#[test]
fn ticks_on_other_pages_keep_their_order_and_save_flows_into_the_old_pages() {
    let pages = vec![vec!["a", "b", "c"], vec!["d", "e"]];
    let mut ticks = Ticks::default();
    ticks.click("e");
    ticks.click("b");
    assert_eq!(ticks.ticked(), ["e", "b"], "across pages, in tick order");
    let saved = ticks.arrange(&pages);
    assert_eq!(saved, [vec!["e", "b", "a"], vec!["c", "d"]]);
}

/// An owner's check like Email endings': each item like name.com, at most `most` items.
fn endings(most: usize) -> impl Fn(&Value) -> bool {
    move |v: &Value| {
        let list = items(v);
        list.len() <= most
            && list.iter().all(|i| {
                i.split_once('.')
                    .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
            })
    }
}

#[test]
fn add_names_each_refusal_and_remove_drops_one_item() {
    let list = vec!["gmail.com".to_owned(), "yahoo.fr".to_owned()];
    assert_eq!(
        add(&list, "GMAIL.com", endings(3)),
        Err(Refusal::Listed),
        "edge 12"
    );
    assert_eq!(add(&list, "nodot", endings(3)), Err(Refusal::Invalid));
    let three = add(&list, "free.fr", endings(3)).unwrap();
    assert_eq!(three.last().map(String::as_str), Some("free.fr"));
    assert_eq!(add(&three, "orange.fr", endings(3)), Err(Refusal::Full));
    assert_eq!(
        remove(&three, 0, endings(3)),
        Some(vec!["yahoo.fr".to_owned(), "free.fr".to_owned()])
    );
    assert_eq!(remove(&three, 9, endings(3)), None);
    assert_eq!(items(&value(&three)), three);
    assert_eq!(items(&Value::Integer(1)), [""; 0]);
}

#[test]
fn the_limit_is_read_from_the_check_through_an_item_it_takes() {
    for most in [1, 2, 7, 20, 33] {
        let read = limit("gmail.com", endings(most));
        assert_eq!(read, Limit::Most(most), "{most}");
    }
    assert_eq!(
        limit("nodot", endings(5)),
        Limit::Unknown,
        "an item the check refuses"
    );
    let any = |_: &Value| true;
    assert_eq!(limit("gmail.com", any), Limit::Unlimited, "no limit");
}
