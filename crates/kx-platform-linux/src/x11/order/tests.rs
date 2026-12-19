use super::*;
use proptest::prelude::*;

/// A window `id` owned by `owner`, neither spared nor on top.
fn win(id: u32, owner: Option<u32>) -> Seen {
    Seen {
        id,
        owner,
        spare: false,
        top: false,
    }
}

#[test]
fn windows_no_manager_lists_lie_over_the_listed_ones_and_none_counts_twice() {
    assert_eq!(all(vec![1, 2], &[7, 2, 8]), [1, 2, 7, 8]);
    assert_eq!(all(vec![1, 2], &[]), [1, 2]);
    assert_eq!(all(Vec::new(), &[7]), [7]);
}

#[test]
fn a_spared_window_its_shadow_and_its_tip_are_left_alone() {
    // Bottom to top: the keyboard's shadow and the keyboard, Settings' shadow, Settings and its tip.
    let (kb_shadow, kb, set_shadow, settings, tip) = (1, 2, 3, 4, 5);
    let seen = [
        win(kb_shadow, None),
        win(kb, Some(kb_shadow)),
        win(set_shadow, None),
        Seen {
            spare: true,
            ..win(settings, Some(set_shadow))
        },
        win(tip, Some(settings)),
    ];
    assert_eq!(spared(&seen), [false, false, true, true, true]);
    assert_eq!(spared(&[win(kb, None)]), [false], "nothing spared");
    assert!(spared(&[]).is_empty());
}

#[test]
fn owners_go_up_before_the_windows_they_own() {
    // Bottom to top: a tip, the keyboard it belongs to, then the keyboard's shadow that owns the keyboard.
    let (tip, kb, shadow) = (7, 8, 9);
    let kept = [win(tip, Some(kb)), win(kb, Some(shadow)), win(shadow, None)];
    assert_eq!(raise_order(&kept), [shadow, kb, tip]);
}

#[test]
fn a_window_comes_up_with_those_it_owns_but_not_with_its_own_shadow() {
    let (shadow, kb, tip, bar) = (1, 2, 3, 4);
    let seen = [
        win(shadow, None),
        win(kb, Some(shadow)),
        win(tip, Some(kb)),
        win(bar, None),
    ];
    let up = |id| family(&seen, id).iter().map(|s| s.id).collect::<Vec<_>>();
    assert_eq!(up(shadow), [shadow, kb, tip]);
    assert_eq!(up(kb), [kb, tip]);
    assert_eq!(up(bar), [bar]);
    assert!(up(9).is_empty(), "gone meanwhile");
}

#[test]
fn families_keep_their_order_and_the_top_one_goes_last() {
    // Bottom to top: the keyboard with its tip, then the voice bar with its shadow.
    let (kb, tip, bar_shadow, bar) = (1, 2, 3, 4);
    let kept = [
        win(kb, None),
        win(tip, Some(kb)),
        win(bar_shadow, None),
        win(bar, Some(bar_shadow)),
    ];
    assert_eq!(raise_order(&kept), [kb, tip, bar_shadow, bar]);
    let mut shown = kept;
    shown[1].top = true;
    assert_eq!(
        raise_order(&shown),
        [bar_shadow, bar, kb, tip],
        "a pop-up named top lands in front with its family"
    );
}

#[test]
fn an_owner_loop_ends_where_it_closes() {
    let kept = [win(1, Some(2)), win(2, Some(1))];
    let order = raise_order(&kept);
    assert_eq!(order.len(), 2);
    assert!(order.contains(&1) && order.contains(&2));
}

#[test]
fn a_foreign_window_above_a_guarded_one_covers_it() {
    let (ours, none) = (|w: u32| w < 10, |_: u32| false);
    assert!(
        covered(&[1, 2, 20], &[1, 2], ours, none),
        "an above window came over"
    );
    assert!(
        covered(&[1, 20, 2], &[1, 2], ours, none),
        "between two of ours"
    );
    assert!(!covered(&[20, 1, 2], &[1, 2], ours, none), "below ours");
    assert!(
        !covered(&[1, 2, 3], &[1, 2], ours, none),
        "our own unguarded window"
    );
    assert!(
        !covered(&[20, 21], &[1, 2], ours, none),
        "none of ours shows"
    );
    assert!(!covered(&[], &[], ours, none));
}

proptest! {
    #[test]
    fn every_window_goes_up_once_after_its_owner(owners in prop::collection::vec(0u32..10, 0..10)) {
        // Window i + 1 is owned by a lower-numbered window or none, so owners never loop.
        let kept: Vec<Seen> = owners
            .iter()
            .zip(1u32..)
            .map(|(&o, id)| win(id, (o % id != 0).then_some(o % id)))
            .collect();
        let order = raise_order(&kept);
        prop_assert_eq!(order.len(), kept.len());
        for (i, id) in order.iter().enumerate() {
            prop_assert!(!order[..i].contains(id), "once each");
            let owner = kept.iter().find(|s| s.id == *id).and_then(|s| s.owner);
            prop_assert!(owner.is_none_or(|o| order[..i].contains(&o)), "after its owner");
        }
    }
}

#[test]
fn the_focus_goes_back_to_neither_a_panel_the_desktop_nor_a_minimised_window() {
    let (dock, desk, normal, hidden, above) = (1, 2, 3, 9, 8);
    let untypable = [dock, desk];
    assert!(reachable(&[normal], &[above], &untypable, hidden));
    assert!(
        reachable(&[], &[], &untypable, hidden),
        "no type is a normal window"
    );
    assert!(!reachable(&[dock], &[], &untypable, hidden));
    assert!(!reachable(&[normal, desk], &[], &untypable, hidden));
    assert!(!reachable(&[normal], &[hidden], &untypable, hidden));
}

#[test]
fn a_window_in_a_higher_layer_never_counts_as_covering() {
    let (ours, notice) = (|w: u32| w < 10, |w: u32| w == 30);
    assert!(
        !covered(&[1, 30], &[1], ours, notice),
        "a notification or full-screen window"
    );
    assert!(
        covered(&[1, 30, 20], &[1], ours, notice),
        "an above window still covers"
    );
}

#[test]
fn full_screen_windows_and_notices_lie_above_our_layer() {
    let (notice, osd, normal, full, above) = (1, 2, 3, 9, 8);
    let (kinds, states) = ([notice, osd], [full]);
    assert!(beyond(&[notice], &[], &kinds, &states));
    assert!(beyond(&[normal], &[above, full], &kinds, &states));
    assert!(!beyond(&[normal], &[above], &kinds, &states));
    assert!(
        !beyond(&[], &[], &kinds, &states),
        "no type is a normal window"
    );
}

#[test]
fn a_window_gone_meanwhile_is_skipped_and_the_rest_go_on() {
    const GONE: i32 = 3;
    let act = |w: u32| {
        if w == 2 {
            Err(UiError::Refused(GONE))
        } else {
            Ok(())
        }
    };
    assert_eq!(each(&[1, 2, 3], GONE, act), Ok(vec![1, 3]));
    let refused = |w: u32| {
        if w == 2 {
            Err(UiError::Refused(GONE + 1))
        } else {
            Ok(())
        }
    };
    assert_eq!(
        each(&[1, 2, 3], GONE, refused),
        Err(UiError::Refused(GONE + 1)),
        "another refusal stops"
    );
    assert_eq!(each(&[], GONE, act), Ok(vec![]));
}

#[test]
fn the_window_to_give_back_to_follows_the_front_one() {
    let (editor, ours, other) = (Some(5), Some(7), Some(6));
    assert_eq!(
        front_after(other, true, editor),
        other,
        "another app came to the front"
    );
    assert_eq!(
        front_after(ours, false, editor),
        editor,
        "ours took it: the last one stays"
    );
    assert_eq!(
        front_after(None, false, editor),
        None,
        "no X11 window has it, as a Wayland app does"
    );
}
