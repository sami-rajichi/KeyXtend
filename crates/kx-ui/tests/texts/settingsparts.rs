//! Arrange shortcuts' and Keyboard parts' views the Qt Quick tests draw (`qmltest/fixtures/settingsparts.js`), as the
//! hub writes them over every owner's defaults in each language: the tiles fresh, ticked, on their second page and once
//! saved, the parts all shown, then with the lane's neighbours and the side block hidden, and a newer section's tiles.

use crate::qml::{HEAD, LANGS, fixture, var};
use crate::settingsview::{newer, plain, view};
use kx_ui::settings_acts as acts;
use serde_json::{Map, Value};

/// The fixture's file name.
pub const FILE: &str = "settingsparts.js";
/// The keyboard owner, its Arrange row's key and its Keyboard parts row's key.
const OWNER: &str = "keyboard";
const ARRANGE: &str = "shortcut_pages";
const SIDE: &str = "side";
/// The tiles the ticked view ticks, in order, and the parts the hidden view hides.
const TICKS: [&str; 2] = ["paste", "copy"];
const HIDDEN: [(&str, &str); 3] = [("ui", "word_menu"), ("ui", "sizes"), (OWNER, SIDE)];

/// Each Arrange and Keyboard parts view in language `tag`, by the name the tests read it under.
fn views(tag: &str) -> Value {
    let mut out = Map::new();
    let hub = plain(tag);
    let mut put = |name: &str, v: Value| out.insert(name.to_owned(), v);
    assert!(hub.settings_act(acts::SECTION, "", OWNER, 0));
    assert!(hub.settings_act(acts::OPEN, OWNER, ARRANGE, 0));
    put("arrange", view(&hub));
    for id in TICKS {
        assert!(hub.settings_act(acts::TILE, "", id, 0), "{id}");
    }
    put("ticked", view(&hub));
    assert!(hub.settings_act(acts::PAGE, "", "", 1));
    put("second", view(&hub));
    assert!(hub.settings_act(acts::SAVE, "", "", 0));
    put("saved", view(&hub));
    assert!(hub.settings_act(acts::BACK, "", "", 0));
    assert!(hub.settings_act(acts::OPEN, OWNER, SIDE, 0));
    put("parts", view(&hub));
    for (owner, key) in HIDDEN {
        assert!(hub.settings_act(acts::PART, owner, key, 0), "{key}");
    }
    put("off", view(&hub));
    let hub = newer(tag, OWNER);
    assert!(hub.settings_act(acts::SECTION, "", OWNER, 0));
    assert!(hub.settings_act(acts::OPEN, OWNER, ARRANGE, 0));
    put("newer", view(&hub));
    Value::Object(out)
}

#[test]
fn the_settings_parts_fixture_matches_the_hub() {
    let all = LANGS.iter().map(|t| ((*t).to_owned(), views(t)));
    let text = format!(
        "{HEAD}{}",
        var("views", &Value::Object(all.collect()), false)
    );
    fixture(FILE.to_owned(), &text);
}
