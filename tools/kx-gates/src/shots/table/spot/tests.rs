//! Tests of what the scenes name.

use super::*;
use crate::shots::area;

#[test]
fn a_place_beside_a_thing_belongs_to_that_thing() {
    let save = Spot::Part("fill.save".into());
    let beside = Spot::By(By {
        of: Box::new(save.clone()),
        lies: "beside".into(),
    });
    assert!(beside.of_panel() && beside.of_app() && !beside.on_desk());
    assert_eq!((beside.beside(), beside.bare()), (Some(&save), &save));
    assert_eq!(beside.parts(), ["fill.save"]);
    assert_eq!(save.beside(), None);
}

#[test]
fn whatever_names_a_key_is_the_apps_and_gives_its_ids() {
    let ids = ["bar.mode".to_string(), "bar.mode_on".into()];
    let either = Spot::Either(ids.to_vec());
    assert!(either.of_keys() && either.of_app() && !either.of_panel());
    assert_eq!(either.ids(), ids);
    let well = Spot::Between("settings.row.scroll.slow".into());
    assert!(well.of_panel() && !well.of_keys() && well.ids().is_empty());
    assert!(!Spot::Badge.of_keys() && Spot::Badge.of_app());
}

#[test]
fn room_around_a_thing_leaves_it_what_it_is() {
    let grown = |of: Spot, by| {
        let of = Box::new(of);
        Spot::Grown(Grown { of, by })
    };
    let chips = Spot::All(vec!["words.chip-0".into(), "words.chip-1".into()]);
    let row = grown(chips.clone(), 4);
    assert!(row.of_keys() && row.of_app() && !row.of_panel() && !row.text());
    assert_eq!((row.ids(), row.bare()), (chips.ids(), &chips));
    let line = grown(grown(Spot::Line, 1), 2);
    assert!(line.text() && line.worded() && line.on_desk());
    assert!(grown(Spot::Tile(3), 1).of_panel() && grown(Spot::Keyboard, 1).of_app());
    let Spot::Grown(four) = row else {
        unreachable!("just made")
    };
    let box_ = area::rect(100, 50, 30, 20);
    assert_eq!(four.around(box_, 2.5), area::rect(90, 40, 50, 40));
}

#[test]
fn whatever_lies_in_settings_gives_the_ids_of_its_parts() {
    let ids = [
        "settings.rail.look".to_string(),
        "settings.rail.system".into(),
    ];
    let list = Spot::Parts(ids.to_vec());
    assert_eq!(list.parts(), ids);
    let act = Spot::Act("settings.row.kernel.quit".into());
    assert_eq!(act.parts(), ["settings.row.kernel.quit"]);
    assert_eq!(Spot::Choice(0).parts(), Vec::<String>::new());
    for spot in [list, act, Spot::Choice(0)] {
        assert!(
            spot.of_panel() && spot.of_app() && spot.worded(),
            "{spot:?}"
        );
    }
}
