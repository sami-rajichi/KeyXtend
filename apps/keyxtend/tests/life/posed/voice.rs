//! The dictation bar and the Voice panel of the copy that is filmed: each page that a pose names shows as `bookvoice.js` has
//! it, while the real module is off.

use super::{Film, Kept, LANG, book};
use kx_ui::Hub;
use std::fs;
use toml::{Table, Value};

/// The pages, and the made-up texts, each as its own test holds it.
const PAGES: &str = include_str!("../../../../../crates/kx-ui/qmltest/fixtures/bookvoice.js");
const SAID: &str = include_str!("../../../../../tools/kx-gates/kx-gates-shots-voice.toml");
/// The settings that keep the real module and Snip's off, as the tool's zooms for these pictures do.
pub const OFF: &str = "[kernel]\ndisabled = [\"voice\", \"snip\"]\n";
/// The pages that `bookvoice.js` has with as many rows as a new copy's settings give.
const SHOWN: [&str; 5] = ["listens", "no-model", "typed", "home", "options"];

/// The pose `number` with the page `shows`, as the picture tool writes one.
fn text(number: u32, shows: &str) -> String {
    let all: Table = SAID.parse().unwrap();
    let mut own = all["said"][LANG].as_table().unwrap().clone();
    own.insert("shows".into(), shows.into());
    own.insert("iso".into(), LANG.into());
    let own = Table::from_iter([("voice".to_owned(), Value::from(own))]);
    format!("number = {number}\n{own}")
}

/// Goes through the pages as the tool's scenes do; the last one goes with the next pose.
pub fn pages(film: &mut Film) {
    let shown: Kept = |hub| hub.voice_json().to_string();
    for name in SHOWN {
        film.number += 1;
        fs::write(&film.file, text(film.number, name)).unwrap();
        let want = super::told(&book(PAGES)[LANG][name]);
        film.until(shown, name, |now| super::told(now) == want);
    }
    film.pose("saved", "");
    let gone = |now: &serde_json::Value| now["bar"]["state"] == "hidden" && now["panel"].is_null();
    film.until(shown, "nothing", gone);
    assert_eq!(Hub::voice_level(&film.hub).to_bits(), 0.0_f64.to_bits());
}
