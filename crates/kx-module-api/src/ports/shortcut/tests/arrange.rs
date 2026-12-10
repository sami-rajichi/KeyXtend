//! Save order: ticked ids first in tick order, the rest in their old order, each page keeping its room.

use super::super::arrange;
use proptest::prelude::*;

/// Pages of one-letter ids.
fn pages(rows: &[&str]) -> Vec<Vec<char>> {
    rows.iter().map(|r| r.chars().collect()).collect()
}

#[test]
fn no_ticks_keep_the_pages() {
    let old = pages(&["abc", "de"]);
    assert_eq!(arrange(&old, &[]), old);
}

#[test]
fn ticks_across_pages_go_first_in_tick_order_and_each_page_keeps_its_room() {
    let old = pages(&["abc", "de", "f"]);
    assert_eq!(arrange(&old, &['e', 'b', 'f']), pages(&["ebf", "ac", "d"]));
}

#[test]
fn a_second_tick_and_an_unknown_id_are_ignored() {
    let old = pages(&["abc", "de"]);
    assert_eq!(arrange(&old, &['d', 'x', 'd', 'a']), pages(&["dab", "ce"]));
}

#[test]
fn an_empty_page_stays_empty() {
    let old = pages(&["ab", "", "c"]);
    assert_eq!(arrange(&old, &['c']), pages(&["ca", "", "b"]));
}

/// Pages with unique ids `0..n`, from the page lengths `rooms`.
fn numbered(rooms: &[usize]) -> Vec<Vec<usize>> {
    let mut next = 0..;
    let page = |&room: &usize| next.by_ref().take(room).collect();
    rooms.iter().map(page).collect()
}

proptest! {
    #[test]
    fn random_ticks_never_lose_or_repeat_an_id(
        rooms in prop::collection::vec(0usize..6, 0..5),
        ticks in prop::collection::vec(0usize..30, 0..12),
    ) {
        let old = numbered(&rooms);
        let new = arrange(&old, &ticks);
        let room = |p: &[Vec<usize>]| p.iter().map(Vec::len).collect::<Vec<_>>();
        prop_assert_eq!(room(&new), room(&old));
        let (mut was, mut now) = (old.concat(), new.concat());
        let mut first = Vec::new();
        for t in &ticks {
            if was.contains(t) && !first.contains(t) {
                first.push(*t);
            }
        }
        prop_assert_eq!(&now[..first.len()], &first[..]);
        let rest: Vec<usize> = was.iter().copied().filter(|id| !first.contains(id)).collect();
        prop_assert_eq!(&now[first.len()..], &rest[..]);
        was.sort_unstable();
        now.sort_unstable();
        prop_assert_eq!(now, was);
    }
}
