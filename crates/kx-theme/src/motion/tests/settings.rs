//! The Settings window's switch (design/settings-parts.css .kn), whose knob slides to its end and overshoots a little,
//! and a starting feature's loader (.stat.run .i), which turns.

use super::*;

#[test]
fn a_switch_knob_slides_as_the_mock_up_and_stands_still_with_reduced_motion() {
    let m = load().expect("motion.toml loads");
    let knob = &m.full.moves["toggle"];
    assert_eq!(
        (knob.ms, knob.bez),
        (180, [0.3, 1.4, 0.5, 1.0, 1.0, 1.0]),
        ".kn transition: left .18s cubic-bezier(.3,1.4,.5,1)"
    );
    assert_eq!(m.reduced.moves["toggle"].ms, 0);
}

#[test]
fn a_starting_features_loader_turns_as_the_mock_up_and_stands_still_with_reduced_motion() {
    let m = load().expect("motion.toml loads");
    let spin = &m.full.moves["spin"];
    assert_eq!(
        (spin.ms, spin.bez),
        (1000, [0.0, 0.0, 1.0, 1.0, 1.0, 1.0]),
        ".stat.run .i: spin 1s linear infinite"
    );
    assert_eq!(m.reduced.moves["spin"].ms, 0);
}
