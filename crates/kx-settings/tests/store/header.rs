//! The file's header line: first in every save, dropped at load, never doubled, and read past by `peek`.

use crate::spec::{HOLD, Hold, SPEC, defaults_with, folder, open, saved, with_file};
use kx_settings::{FILE_HEADER, peek, peek_section};
use std::fs;
use toml::Value;

#[test]
fn a_saved_file_starts_with_the_header_line() {
    let (_dir, files) = folder("header");
    let (mut store, _) = open(&files);
    store.set(HOLD, "max_ms", Value::Integer(900)).unwrap();
    store.save().unwrap();
    let text = fs::read_to_string(&files.settings).unwrap();
    assert_eq!(text.lines().next(), FILE_HEADER.lines().next());
    assert_eq!(text, saved("[hold]\nversion = 3\nmax_ms = 900\n"));
}

#[test]
fn a_store_with_nothing_changed_saves_the_header_alone() {
    let (_dir, files) = folder("headeronly");
    let (mut store, _) = open(&files);
    store.save().unwrap();
    assert_eq!(fs::read_to_string(&files.settings).unwrap(), FILE_HEADER);
}

#[test]
fn save_load_save_gives_the_same_text_with_one_header() {
    let (_dir, files) = folder("headertwice");
    let (mut store, _) = open(&files);
    store.set(HOLD, "sound", Value::Boolean(false)).unwrap();
    store.save().unwrap();
    let first = fs::read_to_string(&files.settings).unwrap();
    let (mut again, report) = open(&files);
    assert!(report.notices.is_empty() && !again.needs_save());
    again.save().unwrap();
    let second = fs::read_to_string(&files.settings).unwrap();
    assert_eq!(second, first);
    assert_eq!(second.matches(FILE_HEADER).count(), 1, "{second}");
}

#[test]
fn a_hand_written_file_without_the_header_loads_and_gains_it_on_save() {
    let (_dir, files) = with_file("headerless", "[hold]\nmax_ms = 900\n");
    let (mut store, report) = open(&files);
    assert!(report.notices.is_empty());
    assert_eq!(store.get(HOLD), Some(&defaults_with("max_ms = 900")));
    store.save().unwrap();
    let text = fs::read_to_string(&files.settings).unwrap();
    assert_eq!(text, saved("[hold]\nversion = 3\nmax_ms = 900\n"));
}

#[test]
fn peek_and_peek_section_read_a_file_with_the_header() {
    let (_dir, files) = folder("headerpeek");
    let (mut store, _) = open(&files);
    store.set(HOLD, "max_ms", Value::Integer(900)).unwrap();
    store.save().unwrap();
    let file = peek(&files);
    let section = file.as_ref().and_then(|f| f.get(HOLD.as_str()));
    assert_eq!(
        section.and_then(|s| s.get("max_ms")),
        Some(&Value::Integer(900))
    );
    let hold: Hold = peek_section(file.as_ref(), HOLD, &SPEC).unwrap();
    assert_eq!((hold.min_ms, hold.max_ms, hold.sound), (100, 900, true));
}
