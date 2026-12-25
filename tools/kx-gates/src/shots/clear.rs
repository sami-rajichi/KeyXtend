//! Says whether only our own windows lie in a box: the test build's and the ground, which must lie under all of it.
//! `live` asks Windows; the rule itself is plain and tested with made-up windows.

use std::collections::HashSet;
use std::hash::Hash;

use kx_module_api::ports::Rect;

use super::area;

pub mod live;

/// What the rule needs to know of a window one can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    /// Its program's process.
    pub pid: u32,
    /// Its box on the screen.
    pub area: Rect,
}

/// What lies in the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found<W> {
    /// Only what is ours.
    Ours,
    /// This window of another program.
    Foreign(W),
    /// Something of the box lies outside the ground.
    Open,
}

/// The windows of the screen in Windows' two lists, each with the top one first.
#[derive(Debug, Clone, Copy)]
pub struct Lists<'a, W> {
    /// The desktop's, which leave out Windows' own layers, such as notifications and the Start menu.
    pub desktop: &'a [W],
    /// Every one, those layers too.
    pub every: &'a [W],
}

impl<W: Copy + Eq + Hash> Lists<'_, W> {
    /// Windows' own layers, the top one first: they come and go by themselves.
    pub fn layers(self) -> impl Iterator<Item = W> {
        let desktop: HashSet<W> = self.desktop.iter().copied().collect();
        let every = self.every.iter().copied();
        every.filter(move |w| !desktop.contains(w))
    }
}

/// Looks at `lists`: every window that meets `area` must belong to one of `ours`, unless it surely lies under the window
/// `ground`, which means under it in both lists; and the ground must hold all of `area`. A window that is hidden or
/// went meanwhile gives no facts and is passed over.
pub fn look<W: Copy + Eq + Hash>(
    lists: Lists<W>,
    ground: W,
    facts: impl Fn(W) -> Option<Facts>,
    ours: &[u32],
    area: Rect,
) -> Found<W> {
    let under = |list: &[W]| -> Option<HashSet<W>> {
        let at = list.iter().position(|w| *w == ground)?;
        Some(list[at + 1..].iter().copied().collect())
    };
    let (Some(one), Some(other)) = (under(lists.desktop), under(lists.every)) else {
        return Found::Open;
    };
    let below = |w: &W| *w == ground || (one.contains(w) && other.contains(w));
    let all = lists.every.iter().chain(lists.desktop).copied();
    for w in all.filter(|w| !below(w)) {
        let Some(f) = facts(w) else { continue };
        if area::meet(f.area, area).is_some() && !ours.contains(&f.pid) {
            return Found::Foreign(w);
        }
    }
    match facts(ground) {
        Some(f) if area::holds(f.area, area) => Found::Ours,
        _ => Found::Open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        x: 100,
        y: 100,
        w: 200,
        h: 200,
    };
    const APP: u32 = 7;
    const OTHER: u32 = 9;
    const ALL: [i32; 4] = [0, 0, 1000, 1000];
    /// A box inside `AREA`.
    const IN: [i32; 4] = [150, 150, 50, 50];

    /// Looks at made-up windows by their numbers: `known` gives a window's program and box, and 0 is the ground.
    fn found(desktop: &[usize], every: &[usize], known: &[(u32, [i32; 4])]) -> Found<usize> {
        let facts = |n: usize| {
            let (pid, r) = *known.get(n)?;
            let area = area::rect(r[0], r[1], r[2], r[3]);
            Some(Facts { pid, area })
        };
        look(Lists { desktop, every }, 0, facts, &[APP], AREA)
    }

    /// `found` when both lists say the same.
    fn both(list: &[usize], known: &[(u32, [i32; 4])]) -> Found<usize> {
        found(list, list, known)
    }

    #[test]
    fn our_windows_over_the_ground_are_clear_whatever_lies_under_it() {
        let known = [
            (1, ALL),
            (APP, [150, 150, 500, 50]),
            (OTHER, [300, 0, 50, 1000]),
            (OTHER, ALL),
        ];
        assert_eq!(
            both(&[1, 2, 0, 3], &known),
            Found::Ours,
            "one only touches the box's edge, the other lies under the ground"
        );
    }

    #[test]
    fn a_foreign_window_in_the_box_is_named_even_by_one_pixel_or_under_ours() {
        let known = [(1, ALL), (APP, ALL), (OTHER, [299, 299, 5, 5])];
        assert_eq!(both(&[1, 2, 0], &known), Found::Foreign(2));
    }

    #[test]
    fn a_notification_that_only_the_full_list_holds_is_named_wherever_it_stands_there() {
        let known = [(1, ALL), (APP, ALL), (OTHER, IN)];
        for every in [[2, 1, 0], [1, 2, 0], [1, 0, 2]] {
            let got = found(&[1, 0], &every, &known);
            assert_eq!(got, Found::Foreign(2), "{every:?}");
        }
    }

    #[test]
    fn a_layer_is_what_only_the_full_list_holds() {
        let lists = Lists {
            desktop: &[1, 0],
            every: &[4, 1, 0, 3],
        };
        assert_eq!(lists.layers().collect::<Vec<i32>>(), [4, 3]);
    }

    #[test]
    fn a_foreign_window_whose_order_the_lists_do_not_agree_on_counts_as_over_the_box() {
        let known = [(1, ALL), (OTHER, IN)];
        assert_eq!(found(&[0, 1], &[1, 0], &known), Found::Foreign(1));
        assert_eq!(found(&[1, 0], &[0, 1], &known), Found::Foreign(1));
        assert_eq!(found(&[0, 1], &[0], &known), Found::Foreign(1), "or missed");
        assert_eq!(found(&[0, 1], &[0, 1], &known), Found::Ours);
    }

    #[test]
    fn a_layer_beside_the_box_and_a_hidden_one_do_not_count() {
        let known = [(1, ALL), (OTHER, [300, 100, 90, 90])];
        assert_eq!(found(&[0], &[1, 2, 0], &known), Found::Ours);
    }

    #[test]
    fn a_ground_that_does_not_reach_or_is_not_there_leaves_the_box_open() {
        assert_eq!(both(&[0], &[(1, [0, 0, 250, 1000])]), Found::Open);
        let known = [(1, ALL), (APP, ALL)];
        assert_eq!(both(&[1], &known), Found::Open);
        assert_eq!(found(&[0], &[1], &known), Found::Open, "missing in one");
        assert_eq!(found(&[1], &[0], &known), Found::Open, "or the other");
        assert_eq!(both(&[], &known), Found::Open);
        assert_eq!(both(&[0], &[]), Found::Open, "hidden");
    }

    #[test]
    fn a_window_without_a_size_is_passed_over() {
        let known = [(1, ALL), (OTHER, [150, 150, 0, 0])];
        assert_eq!(both(&[1, 0], &known), Found::Ours);
    }
}
