//! The absent pictures, calendar, backup boxes and places.

use super::folder;
use crate::absent::{NoBoxes, NoCalendar, NoPictures, NoPlaces};
use kx_module_api::ports::{
    BoxConfig, BoxError, Boxes, Calendar, DibAsk, EncodeAsk, ImageCodec, Padlock, PictureAsk,
    PictureConfig, PictureError, Pictures, PlaceError, PlaceState, Places, Shot,
};
use kx_module_api::{Redacted, Secret, Zeroizing};

/// No bytes.
fn none() -> Redacted<Vec<u8>> {
    Redacted::new(Vec::new())
}

#[test]
fn every_picture_fails_and_is_not_asked_again() {
    let cfg = PictureConfig {
        deadline_ms: 0,
        idle_s: 0,
        memory_mb: 0,
        max_pixels: 0,
        restart_ms: 0,
        restart_max_ms: 0,
    };
    let mut run = NoPictures.open(cfg);
    let draw = PictureAsk {
        codec: ImageCodec::Png,
        bytes: none(),
        side: 1,
    };
    let dib = DibAsk {
        png: none(),
        max_bytes: 0,
    };
    let shot = Shot::new(1, 1, vec![0; 4]).unwrap();
    assert_eq!(run.draw(draw).err(), Some(PictureError::Gone));
    assert_eq!(run.dib(dib).err(), Some(PictureError::Gone));
    assert_eq!(
        run.encode(EncodeAsk { shot }).err(),
        Some(PictureError::Gone)
    );
}

#[test]
fn the_calendar_tells_utc_after_1970() {
    let now = NoCalendar.now();
    assert_eq!(now.offset_min, 0);
    assert!(
        now.unix_ms > 0 && now.hour < 24 && now.minute < 60,
        "{now:?}"
    );
}

#[test]
fn every_box_call_fails() {
    let cfg = BoxConfig {
        deadline_ms: 0,
        idle_s: 0,
        restart_ms: 0,
        restart_max_ms: 0,
    };
    let mut run = NoBoxes.start(cfg);
    let word: Secret = Redacted::new(Zeroizing::new("word".to_owned()));
    let lock = Padlock {
        recipient: Redacted::new(String::new()),
        locked: none(),
    };
    assert_eq!(run.padlock(&word, 0).err(), Some(BoxError::Failed));
    assert_eq!(run.seal(&lock, &[]).err(), Some(BoxError::Failed));
    assert_eq!(run.open(&[], &word).err(), Some(BoxError::Failed));
    assert_eq!(run.check(&lock, &word).err(), Some(BoxError::Failed));
    assert_eq!(run.keepass(&[], &word).err(), Some(BoxError::Failed));
}

#[test]
fn no_place_is_found_listed_read_or_written() {
    let here = folder();
    assert!(NoPlaces.suggested().is_empty() && NoPlaces.find().is_empty());
    assert_eq!(NoPlaces.folders(None), Ok(Vec::new()));
    assert_eq!(NoPlaces.folders(Some(&here)), Ok(Vec::new()));
    assert_eq!(NoPlaces.files(&here, "kxbox"), Ok(Vec::new()));
    assert_eq!(NoPlaces.modified(&here), None);
    assert_eq!(NoPlaces.read(&here, 1).err(), Some(PlaceError::Io));
    assert_eq!(NoPlaces.write(&here, b"box"), Err(PlaceError::Io));
    assert_eq!(NoPlaces.state(&here, 1), PlaceState::Missing);
}
