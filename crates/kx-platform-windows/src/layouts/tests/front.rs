//! The layout in front and the switch request skip our windows (ADR-0064): with Settings in front, the keyboard keeps
//! the language of the app the user typed in, and a language step goes to that app. Keys sent to our window map with
//! its own layout, as they go nowhere else.

use kx_module_api::ports::SwitchError;

use super::{AR, EN, Fake, OURS, TYPED, WINDOW};
use crate::layouts::{foreground, switch, target};

#[test]
fn with_our_window_in_front_a_switch_goes_to_the_last_app_the_user_typed_in() {
    let fake = Fake {
        focus: Some(OURS),
        typed: Some(TYPED),
        ..Fake::new()
    };
    assert_eq!(switch(&fake, EN), Ok(()));
    assert_eq!(*fake.posts.borrow(), [(TYPED, EN)], "never our own window");
}

#[test]
fn with_our_window_in_front_and_no_other_app_a_switch_has_no_target() {
    let fake = Fake {
        focus: Some(OURS),
        typed: None,
        ..Fake::new()
    };
    assert_eq!(switch(&fake, EN), Err(SwitchError::NoTarget));
    assert!(
        fake.posts.borrow().is_empty(),
        "nothing posted to our window"
    );
}

#[test]
fn another_app_in_front_gets_the_switch_itself() {
    let fake = Fake {
        focus: Some(WINDOW),
        typed: Some(TYPED),
        ..Fake::new()
    };
    assert_eq!(switch(&fake, EN), Ok(()));
    assert_eq!(*fake.posts.borrow(), [(WINDOW, EN)]);
}

#[test]
fn with_our_window_in_front_the_layout_is_the_last_app_the_user_typed_in() {
    let fake = Fake {
        focus: Some(OURS),
        typed: Some(TYPED),
        ..Fake::new()
    };
    assert_eq!(
        foreground(&fake),
        Some(AR),
        "never our own thread's English"
    );
}

#[test]
fn with_our_window_in_front_and_no_other_app_there_is_no_layout() {
    let fake = Fake {
        focus: Some(OURS),
        typed: None,
        ..Fake::new()
    };
    assert_eq!(foreground(&fake), None, "the keyboard keeps what it shows");
}

#[test]
fn another_app_in_front_gives_its_own_layout_whatever_came_before() {
    let fake = Fake {
        focus: Some(WINDOW),
        typed: Some(OURS),
        ..Fake::new()
    };
    assert_eq!(foreground(&fake), Some(AR));
}

#[test]
fn keys_sent_with_our_window_in_front_map_with_its_own_layout() {
    let fake = Fake {
        focus: Some(OURS),
        typed: Some(TYPED),
        ..Fake::new()
    };
    assert_eq!(target(&fake), Some(EN), "not the last app's Arabic");
}

#[test]
fn keys_sent_to_another_app_map_with_its_layout_and_with_none_in_front_there_is_none() {
    let front = |focus| Fake {
        focus,
        typed: Some(OURS),
        ..Fake::new()
    };
    assert_eq!(target(&front(Some(WINDOW))), Some(AR));
    assert_eq!(target(&front(None)), None);
}
