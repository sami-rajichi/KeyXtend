//! The app's sounds on the page: each take once, sample for sample, and none the app does not have.

use std::path::Path;

use kx_theme::assets::{SOUND_DIR, sound_files};
use kx_theme::sounds::{Event, Sounds};

use super::super::base64;
use super::*;

/// The app's sounds in the repo, and its folder of them.
fn shipped() -> (Sounds, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    (Sounds::shipped().unwrap(), root.join("assets"))
}

/// A site that plays the sound of `event`, with the app's own files beside it.
fn site(event: &str) -> Kit {
    let mut kit = Kit::new();
    let (sounds, assets) = shipped();
    for name in sounds.files() {
        let file = std::fs::read(assets.join(SOUND_DIR).join(name)).unwrap();
        kit.put(&format!("assets/{SOUND_DIR}/{name}"), file);
    }
    kit.config.sounds = vec![event.to_owned()];
    kit
}

#[test]
fn a_sound_stands_on_the_page_as_the_app_plays_it() {
    let made = site(Event::Key.name()).make().unwrap();
    let (mut sounds, assets) = shipped();
    sounds.cues.retain(|(event, _)| *event == Event::Key);
    let takes = sound_files(&assets, &sounds).unwrap();
    assert!(takes.len() > 1);
    let mut last = 0;
    for (n, take) in takes.iter().enumerate() {
        let samples = base64::encode(&take.samples);
        let one = format!(
            "<script type=\"text/plain\" id=\"sound-key-{}\" data-rate=\"{}\">{samples}</script>",
            n + 1,
            sounds.format.rate
        );
        assert_eq!(made.matches(&one).count(), 1, "take {}", n + 1);
        let at = made.find(&one).unwrap();
        assert!(at > last && at < made.find("let a = 1;").unwrap());
        last = at;
    }
    assert_eq!(made.matches("id=\"sound-").count(), takes.len());
}

#[test]
fn a_page_without_sounds_holds_none() {
    assert!(!Kit::new().make().unwrap().contains("sound-"));
}

#[test]
fn a_sound_the_app_does_not_have_is_refused() {
    let faults = site("bell").make().unwrap_err();
    assert_eq!(faults, ["bell: is no sound of the app"]);
}

#[test]
fn a_sound_that_is_not_there_is_refused() {
    let kit = site(Event::Key.name());
    let (sounds, _) = shipped();
    let first = &sounds.cues[0].1.files[0];
    kit.cut(&format!("assets/{SOUND_DIR}/{first}"));
    let faults = kit.make().unwrap_err();
    assert!(faults.len() == 1 && faults[0].contains(first), "{faults:?}");
}
