//! Tests of what the test build hears of a common screen, and of a place where the product would not leave its windows.

use kx_module_api::ports::BASE_DPI;

use super::*;
use crate::shots::place::tests::{SCREEN, usual};
use crate::shots::table::tests::shipped;

#[test]
fn the_test_build_hears_the_scale_it_is_drawn_at() {
    for zoom in &shipped().zoom {
        let place = usual(&zoom.name);
        let heard = f64::from(place.heard().dpi) / f64::from(BASE_DPI);
        assert!((heard - place.app).abs() < 0.01, "{}: {heard}", zoom.name);
        assert_eq!(place.heard().work, SCREEN.work);
    }
}

#[test]
fn only_a_keyboard_that_hangs_past_the_work_area_has_more_room_there() {
    assert_eq!(
        (usual("board").past(), usual("window").past()),
        (None, None)
    );
    for zoom in ["fill", "copies"] {
        let place = usual(zoom);
        let [right, down] = place.past().expect("it hangs");
        let (kb, work) = (place.keyboard, SCREEN.work);
        assert_eq!(right, 0, "{zoom}");
        assert!(work.h + down > kb.y + kb.h && down < kb.h, "{zoom}: {down}");
    }
    let ring = usual("ring").past();
    assert!(ring.is_some_and(|[right, down]| right > 0 && down > 0));
}

#[test]
fn a_keyboard_that_the_product_would_move_or_shrink_is_refused() {
    let why = |change: fn(&mut Place)| {
        let mut place = usual("fill");
        assert_eq!(place.keeps(0.0), Ok(()));
        change(&mut place);
        place.keeps(0.0).expect_err("it does not stay")
    };
    let off = why(|p| p.keyboard.x = SCREEN.work.x - 20);
    let large = why(|p| p.heard.dpi *= 2);
    assert!(
        [off, large]
            .iter()
            .all(|why| why.contains("move or shrink"))
    );
}

#[test]
fn settings_that_the_product_would_cut_is_refused() {
    let mut place = usual("window");
    assert_eq!(place.keeps(0.0), Ok(()));
    let window = place.settings.as_mut().expect("it opens it");
    window.size[1] = f64::from(SCREEN.work.h) / place.app;
    let why = place.keeps(0.0).expect_err("there is no room at the edge");
    assert!(why.contains("Settings smaller"), "{why}");
}
