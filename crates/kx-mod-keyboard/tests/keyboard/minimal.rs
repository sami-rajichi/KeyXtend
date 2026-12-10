//! The minimal keyboard (P13): with `side` off the board has no side block, pad or gear key, the tray being the way
//! to Settings (edge 9), and no mouse mode stays on without its key; a new shortcut order shows on the
//! layer at once; the face lists the shortcuts it knows.

#![allow(
    clippy::unwrap_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

use crate::assist::{Bench, Said};
use crate::host::GOLDEN;
use crate::known::all;
use crate::layer::{KEY, side};
use crate::rig::Rig;
use kx_mod_keyboard::spec::NEXT_ID;
use kx_mod_keyboard::view::{SHORTCUT_ICON_PREFIX, SHORTCUT_NAME_PREFIX};
use kx_module_api::ports::{FaceError, GrabState, Toggle};
use serde_json::Value;

/// The gear key, which opens Settings.
const GEAR: &str = "settings";

/// The side block switched off.
pub fn off() -> (&'static str, toml::Value) {
    ("side", toml::Value::Boolean(false))
}

/// The plate's width in `r`'s board.
fn width(r: &Rig) -> f64 {
    r.board()["plate"]["w"].as_f64().unwrap()
}

/// The ids of every key `r`'s board draws.
fn ids(r: &Rig) -> Vec<String> {
    let board = r.board();
    let keys = board["keys"].as_array().unwrap().iter();
    keys.map(|k| k["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn with_the_side_block_off_the_board_has_no_side_key_no_pad_and_a_narrower_plate() {
    let full = Rig::new(&GOLDEN, None);
    let r = Rig::new(&GOLDEN, Some(off()));
    assert!(side(&r).is_empty(), "{:?}", side(&r));
    assert!(!ids(&r).contains(&GEAR.to_owned()), "the gear key goes");
    assert_eq!(r.board().get("dpad"), None, "the pad goes");
    assert!(width(&r) < width(&full), "{} < {}", width(&r), width(&full));
    let bar = |r: &Rig| r.board()["bar"]["w"].as_f64().unwrap();
    assert!(bar(&r) < bar(&full), "the top bar follows the plate");
    let main = |r: &Rig| ids(r).len() - side(r).len();
    assert_eq!(main(&r), main(&full), "the main block stays whole");
}

#[test]
fn with_the_side_block_off_a_side_key_is_no_key() {
    let r = Rig::new(&GOLDEN, Some(off()));
    assert_eq!(r.tap(GEAR), Err(FaceError::UnknownKey));
    assert_eq!(r.tap(KEY), Err(FaceError::UnknownKey));
    assert_eq!(r.press(GEAR), Err(FaceError::UnknownKey));
}

#[test]
fn switching_the_side_block_off_hides_a_shown_layer_and_on_brings_the_usual_keys_back() {
    let mut r = Rig::new(&GOLDEN, None);
    let usual = side(&r);
    r.tap(KEY).unwrap();
    r.restart(Some(off()));
    assert!(side(&r).is_empty());
    assert_eq!(r.board()["layer"], false);
    assert_eq!(r.tap("sc-copy"), Err(FaceError::UnknownKey));
    r.restart(None);
    assert_eq!(side(&r), usual, "the layer stays hidden");
    assert_ne!(r.board().get("dpad"), None::<&Value>);
}

/// Right-click and Grab leave with the side block, so the keyboard asks the mouse module to turn off each
/// mode it hears on, once; the block going is a restart, which asks the mouse module's state anew. Grab that ends
/// into the Right-click it hid, as the mouse module's Grab does, sees that asked off too.
#[test]
fn switching_the_side_block_off_turns_grab_off_and_then_the_right_click_it_gives_back() {
    let mut b = Bench::quiet(None);
    b.mouse(true, false, GrabState::Armed);
    assert!(b.said().is_empty(), "the block shows, so the modes stay");
    b.rig.restart(Some(off()));
    assert_eq!(b.said(), [Said::Latches(Vec::new()), Said::Ask]);
    b.mouse(true, false, GrabState::Armed);
    assert_eq!(b.said(), [Said::Toggle(Toggle::Grab)]);
    b.mouse(true, false, GrabState::Carrying);
    assert!(b.said().is_empty(), "Grab is asked off once");
    b.mouse(true, true, GrabState::Off);
    assert_eq!(
        b.said(),
        [Said::Toggle(Toggle::RightClick)],
        "Grab gave it back"
    );
    b.mouse(true, false, GrabState::Off);
    assert!(b.said().is_empty(), "both modes are off");
}

/// A keyboard that starts without the side block turns off a mode it hears on, such as the Right-click the
/// mouse module restores at its own start, or Grab alone.
#[test]
fn a_keyboard_without_the_side_block_turns_off_a_mode_it_hears_on() {
    let b = Bench::quiet(Some(off()));
    b.mouse(true, false, GrabState::Off);
    assert!(b.said().is_empty(), "no mode on");
    b.mouse(true, true, GrabState::Off);
    assert_eq!(b.said(), [Said::Toggle(Toggle::RightClick)]);
    b.mouse(true, false, GrabState::Off);
    b.mouse(true, false, GrabState::Armed);
    assert_eq!(b.said(), [Said::Toggle(Toggle::Grab)], "Grab alone");
    b.mouse(true, false, GrabState::Off);
    assert!(b.said().is_empty());
    b.mouse(false, false, GrabState::Off);
    b.mouse(true, true, GrabState::Off);
    assert_eq!(
        b.said(),
        [Said::Toggle(Toggle::RightClick)],
        "a new run is asked again"
    );
}

/// A new order saved by Settings shows on the shown layer at once, through the usual restart.
#[test]
fn a_new_shortcut_order_shows_on_the_shown_layer_at_once() {
    let mut r = Rig::new(&GOLDEN, None);
    r.tap(KEY).unwrap();
    let pages = toml::Value::try_from([vec!["paste", "copy"], vec!["undo"]]).unwrap();
    r.restart(Some(("shortcut_pages", pages)));
    assert_eq!(side(&r), [KEY, "sc-paste", "sc-copy", NEXT_ID]);
}

#[test]
fn the_face_lists_the_known_shortcuts_in_order_named_and_drawn_as_the_layer_does() {
    let r = Rig::new(&GOLDEN, None);
    let listed = r.face.shortcuts();
    let order: Vec<&str> = listed.iter().map(|s| s.id.as_str()).collect();
    let known = all();
    let want: Vec<&str> = known.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(order, want);
    let copy = &listed[0];
    assert_eq!(copy.name, format!("{SHORTCUT_NAME_PREFIX}copy"));
    assert_eq!(copy.icon, format!("{SHORTCUT_ICON_PREFIX}copy"));
}
