//! Tests of what a trial run reads beside its takes: the long take's length and clip, the lead line that names it and
//! the threads, and the runner and codes a model file's engine lists.

use std::path::PathBuf;

use kx_mod_voice::VoiceSettings;
use kx_mod_voice::models::table as models;
use kx_module_api::MS_PER_S;
use kx_test_support::tempdir::TempDir;
use serde_json::json;

use super::super::long::{LongClip, long_ms, suffix};
use super::super::model::Tried;
use super::super::table::lines;
use super::super::{lead, text, with_facts};
use super::{FOLDER, RULE, failed, new_file};
use crate::g22bench::clip::read_ms;

#[test]
fn the_long_take_lasts_a_whole_piece_and_the_pad_kept_after_it() {
    let mut s = VoiceSettings::from_defaults().expect("the defaults");
    let shipped = u32::from(s.piece_s) * MS_PER_S + u32::from(s.pad_ms);
    assert_eq!(long_ms(&s), shipped, "the product's own settings");
    (s.piece_s, s.pad_ms) = (12, 250);
    assert_eq!(long_ms(&s), 12_250);
}

#[test]
fn a_long_clip_is_a_shipped_clip_repeated_and_is_gone_once_dropped() {
    let cfg = crate::config::load().expect("the settings load");
    let (lang, clip) = cfg.g22_bench.clips.iter().next().expect("a clip");
    let from = cfg.dir.join(&cfg.g22_bench.voice_dir).join(&clip.file);
    let dir = TempDir::new("gates-long-clip").expect("a temp folder");
    let to = dir.path().join(suffix(lang));
    let ms = long_ms(&VoiceSettings::from_defaults().expect("the defaults"));
    let made = LongClip::write(&from, ms, to.clone()).expect("written");
    assert_eq!(made.path(), to);
    assert_eq!(read_ms(&to), Ok(ms));
    drop(made);
    assert!(!to.exists(), "deleted with its guard");
    let none = dir.path().join("none.wav");
    assert!(LongClip::write(&none, ms, dir.path().join(suffix(lang))).is_err());
}

#[test]
fn the_lead_names_the_threads_and_the_long_takes_length() {
    let lead = lead("Whisper Small", "cpu", 8, 30_300, 16_384);
    for part in ["Whisper Small", "cpu", "8 threads", "30.3 s", "16384 MB"] {
        assert!(lead.contains(part), "{part}: {lead}");
    }
}

#[test]
fn a_file_lists_its_engines_runner_and_codes_in_order_and_a_row_adds_neither() {
    let (lead, rows) = ("G22 trial", [failed("en", "gone")]);
    let table = lines(lead, &rows, &RULE);
    let file = new_file();
    let shown = text(lead, file.facts(), &rows, &RULE);
    let line = &shown[1];
    assert!(
        line.contains("transcribe") && line.contains("en, fr-FR"),
        "{line}"
    );
    assert!(!line.contains(FOLDER), "codes only: {line}");
    assert_eq!(
        (&shown[0], &shown[2..]),
        (&table[0], &table[1..]),
        "one line after the lead"
    );
    let result = with_facts(json!({ "trial": file.name }), file.facts());
    assert_eq!(
        (&result["runner"], &result["langs"]),
        (&json!("transcribe"), &json!(["en", "fr-FR"]))
    );
    let first = &models().expect("the table loads").rows()[0];
    let row = Tried::row(first, PathBuf::from(FOLDER));
    assert_eq!(
        text(lead, row.facts(), &rows, &RULE),
        table,
        "a row adds no line"
    );
    let plain = json!({ "trial": row.name });
    assert_eq!(with_facts(plain.clone(), row.facts()), plain, "nor any key");
}
