//! What the windows draw, the look and the languages of the keyboard's texts and keys, and the one rule that says a
//! wake changed it, so the windows drop their cached graphics and the hub gives memory back (ADR-0023).

use crate::Rig;
use crate::texts::{rig, switch};
use kx_platform::ui::SysLook;
use kx_ui::{AUTO, Wake};

/// The wakes that may change what is drawn, and those that never do, such as a used latch's.
const DRAWING: [Wake; 4] = [Wake::Settings, Wake::Look, Wake::Texts, Wake::Layout];
const OTHERS: [Wake; 4] = [Wake::Keys, Wake::Notices, Wake::Words, Wake::Clip];

#[test]
fn a_new_language_is_drawn_once_and_the_same_language_again_is_not() {
    let (rig, face, _host) = rig("en-US", "en", AUTO);
    let mut drawn = rig.hub.drawn();
    switch(&rig, &face, "fr");
    assert_eq!(rig.wakes(), [Wake::Texts]);
    assert!(rig.hub.redrawn(Wake::Texts, &mut drawn), "French is new");
    assert!(
        !rig.hub.redrawn(Wake::Texts, &mut drawn),
        "a second wake in French draws nothing new"
    );
    switch(&rig, &face, "fr");
    assert!(rig.wakes().is_empty(), "the same language wakes nothing");
}

#[test]
fn a_wake_that_draws_nothing_new_never_counts_a_change() {
    let (rig, face, _host) = rig("en-US", "en", AUTO);
    let mut drawn = rig.hub.drawn();
    for wake in DRAWING {
        assert!(
            !rig.hub.redrawn(wake, &mut drawn),
            "{wake:?}: nothing changed"
        );
    }
    switch(&rig, &face, "ar");
    for wake in OTHERS {
        assert!(!rig.hub.redrawn(wake, &mut drawn), "{wake:?} never redraws");
    }
    assert!(rig.hub.redrawn(Wake::Texts, &mut drawn), "the change waits");
}

#[test]
fn a_new_look_is_drawn_as_before() {
    let rig = Rig::new();
    let mut drawn = rig.hub.drawn();
    rig.hub.set_sys(SysLook {
        dark: true,
        ..SysLook::default()
    });
    assert!(rig.hub.redrawn(Wake::Look, &mut drawn));
    assert!(!rig.hub.redrawn(Wake::Look, &mut drawn));
}

#[test]
fn under_a_set_language_keys_in_another_language_are_drawn_anew() {
    let (rig, face, _host) = rig("en-US", "en", "fr");
    let mut drawn = rig.hub.drawn();
    switch(&rig, &face, "ar");
    assert_eq!(rig.wakes(), [Wake::Layout], "the texts stay French");
    assert!(
        rig.hub.redrawn(Wake::Layout, &mut drawn),
        "the keys are new"
    );
    assert!(!rig.hub.redrawn(Wake::Layout, &mut drawn));
    switch(&rig, &face, "ar");
    assert!(rig.wakes().is_empty(), "the same layout language");
}
