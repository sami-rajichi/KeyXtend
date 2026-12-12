//! Tests of G22 bench's trial: the model it resolves, the peaks it reads, the card memory it counts and the table it
//! prints; the long take's, the lead's and a file's listed codes' are in `run`, a job's order in `job` and the card
//! counters' in `vram`. None starts a worker or sleeps.

mod job;
mod run;
mod vram;

use std::path::{Path, PathBuf};

use kx_mod_voice::VoiceSettings;
use kx_mod_voice::models::{Other, table as models};
use kx_mod_voice::score::Wrong;
use kx_module_api::ports::{CardId, MB, ModelFacts};
use serde_json::Value;

use super::least;
use super::model::Tried;
use super::peaks::{Peaks, mb, of};
use super::table::{Measured, Sum, TrialRow, Used, lines, passes};
use crate::g22bench::table::{Miss, Timed};
use crate::g22cfg::TrialRule;
use crate::proc::Process;

/// The rule as `models.toml`'s header states it, with a room for the job.
const RULE: TrialRule = TrialRule {
    margin_pct: 25,
    step_mb: 64,
    cap_mb: 16_384,
};
/// The room a trial's model takes in these tests.
const CAP_MB: u32 = 16_384;
/// A models folder, an example drive path.
const FOLDER: &str = r"E:\models";

/// A take that waited `total_ms` after Stop on a 6 s clip with one word wrong of 15.
fn timed(total_ms: u32) -> Timed {
    Timed {
        start_ms: 700,
        load_ms: 500,
        first_use_ms: 900,
        first_ms: Some(total_ms),
        total_ms,
        peak_mb: 1_100,
        wrong: Some(Wrong {
            words: 1,
            total: 15,
        }),
        card: false,
    }
}

/// One job's peaks `set_mb` and `commit_mb`, and the worker's dedicated card memory when on a card.
const fn used((set_mb, commit_mb): (u32, u32), card_mb: Option<u32>) -> Used {
    Used {
        peaks: Peaks { set_mb, commit_mb },
        card_mb,
    }
}

/// A measured row of language `code` whose plain job used `plain` and whose long job used `long`.
fn both(code: &str, plain: Used, long: Used) -> TrialRow {
    let measured = Measured {
        timed: timed(1_500),
        plain,
        long,
    };
    TrialRow {
        lang: code.into(),
        clip_ms: 6_000,
        got: Ok(measured),
    }
}

/// A measured row of `lang` whose plain job used the most: `peaks`, and the dedicated card memory when on a card.
fn row(lang: &str, peaks: (u32, u32), card_mb: Option<u32>) -> TrialRow {
    both(lang, used(peaks, card_mb), used((0, 0), card_mb.map(|_| 0)))
}

/// A row of `lang` with `why` in place of its numbers.
fn failed(lang: &str, why: &str) -> TrialRow {
    TrialRow {
        lang: lang.into(),
        clip_ms: 6_000,
        got: Err(Miss::Fault(why.into())),
    }
}

/// A model file in `FOLDER` whose engine lists the `transcribe` runner and the codes `en` then `fr-FR`.
fn new_file() -> Tried {
    let other = Other {
        name: "new-model-Q8_0.gguf".into(),
        bytes: 600 * MB,
    };
    let facts = ModelFacts {
        runner: "transcribe".into(),
        langs: vec!["en".into(), "fr-FR".into()],
    };
    Tried::file(other, PathBuf::from(FOLDER), facts)
}

#[test]
fn the_rule_takes_the_highest_working_set_commit_and_dedicated_card_memory_over_the_clips() {
    let rows = [
        row("en", (1_000, 1_075), Some(1_100)),
        row("fr", (1_050, 900), Some(1_000)),
        failed("ar", "the model does not know ar"),
    ];
    let sum = Sum::of(&rows).expect("two clips measured");
    assert_eq!((sum.set_mb, sum.commit_mb), (1_050, 1_075));
    assert_eq!(sum.card, Some(1_100));
    assert_eq!(sum.cpu_mb(&RULE), 1_344);
    assert_eq!(sum.card_mb(&RULE), Some(1_408), "1100 plus 25 %, to 64 MB");
    let cpu_only = [row("en", (1_000, 1_075), None)];
    let sum = Sum::of(&cpu_only).expect("measured");
    assert_eq!(sum.card_mb(&RULE), None, "a processor run");
    assert!(
        Sum::of(&[failed("en", "gone")]).is_none(),
        "nothing measured"
    );
}

#[test]
fn the_table_has_one_line_per_clip_of_equal_cells_and_the_rules_numbers() {
    let rows = [
        row("en", (1_000, 1_075), Some(1_100)),
        row("fr", (1_050, 900), None),
        failed("ar", "the job ran out | memory"),
    ];
    let text = lines("G22 trial: Whisper Small on Vulkan1", &rows, &RULE);
    let table: Vec<&String> = text.iter().filter(|l| l.starts_with('|')).collect();
    assert_eq!(table.len(), rows.len() + 2, "a head, a rule, then the rows");
    let cells = |l: &str| l.matches('|').count();
    assert!(
        table.iter().all(|l| cells(l) == cells(table[0])),
        "{text:?}"
    );
    let en = table[2];
    for cell in ["1.5 s", "0.25", "1/15", "1000 MB", "1075 MB", "1100 MB"] {
        assert!(en.contains(cell), "{cell}: {en}");
    }
    assert!(table[4].contains("ran out / memory"), "{text:?}");
    let said = text.join("\n");
    assert!(
        said.contains("cpu_mb 1344") && said.contains("card_mb 1408"),
        "{said}"
    );
    assert!(said.contains("25 %") && said.contains("64 MB"), "{said}");
    assert!(said.contains("dedicated"), "the card's figure: {said}");
    assert!(
        !said.contains("free memory"),
        "never the old figure: {said}"
    );
}

#[test]
fn a_run_with_no_clip_measured_says_the_rule_gives_nothing() {
    let text = lines("G22 trial", &[failed("en", "gone")], &RULE).join("\n");
    assert!(!text.contains("cpu_mb "), "{text}");
    assert!(text.contains("no clip"), "{text}");
}

#[test]
fn a_clip_in_a_language_the_model_does_not_know_is_skipped_and_never_fails_the_run() {
    let skipped = TrialRow {
        lang: "ar".into(),
        clip_ms: 0,
        got: Err(Miss::Unknown),
    };
    let rows = [row("en", (1_000, 1_075), None), skipped];
    let text = lines("G22 trial", &rows, &RULE);
    let ar = &text[4];
    assert!(
        ar.contains("skipped: the model does not know this language"),
        "{text:?}"
    );
    assert!(!ar.contains("failed"), "{ar}");
    assert!(passes(&rows), "a skip is no fail");
    assert!(!failed("fr", "gone").passes(), "a fault fails");
    let line = rows[1].json();
    assert_eq!(
        (&line["skipped"], &line["error"]),
        (&true.into(), &Value::Null)
    );
}

#[test]
fn a_trial_that_skipped_every_clip_measured_nothing_and_fails() {
    let skipped = |lang: &str| TrialRow {
        lang: lang.into(),
        clip_ms: 0,
        got: Err(Miss::Unknown),
    };
    assert!(!passes(&[skipped("en"), skipped("ar")]), "nothing measured");
    assert!(!passes(&[]), "no clip at all");
    assert!(passes(&[row("en", (1_000, 1_075), None), skipped("ar")]));
}

#[test]
fn a_rows_result_line_holds_numbers_and_the_dedicated_card_memory_alone() {
    let line = row("en", (1_000, 1_075), Some(1_100)).json();
    assert_eq!(line["set_mb"], 1_000);
    assert_eq!(line["commit_mb"], 1_075);
    assert_eq!(line["card_dedicated_mb"], 1_100);
    assert_eq!(line["words_wrong"], 1);
    assert!(line["error"].is_null());
    let text = line.to_string();
    for old in ["card_taken_mb", "card_before_mb", "card_after_mb"] {
        assert!(!text.contains(old), "{old}: {text}");
    }
    let gone = failed("en", "gone").json();
    assert_eq!(gone["error"], "gone");
    assert!(gone["set_mb"].is_null());
}

#[test]
fn a_clips_peaks_and_card_memory_are_the_larger_of_its_plain_and_long_jobs() {
    let plain = used((1_000, 1_150), Some(1_100));
    let long = used((1_200, 1_100), Some(1_300));
    let rows = [both("en", plain, long)];
    let sum = Sum::of(&rows).expect("measured");
    assert_eq!(
        (sum.set_mb, sum.commit_mb, sum.card),
        (1_200, 1_150, Some(1_300))
    );
    assert_eq!(
        (sum.cpu_mb(&RULE), sum.card_mb(&RULE)),
        (1_536, Some(1_664))
    );
    let text = lines("G22 trial", &rows, &RULE);
    for cell in ["1/15", "1200 MB", "1150 MB", "1300 MB"] {
        assert!(text[3].contains(cell), "{cell}: {text:?}");
    }
    let line = rows[0].json();
    assert_eq!(line["set_mb"], 1_200);
    assert_eq!(line["card_dedicated_mb"], 1_300);
    assert_eq!(line["plain"]["set_mb"], 1_000);
    assert_eq!(line["plain"]["card_dedicated_mb"], 1_100);
    assert_eq!(line["long"]["card_dedicated_mb"], 1_300);
}

#[test]
fn a_peak_counts_whole_mb_rounded_up() {
    let one = usize::try_from(MB).expect("fits");
    assert_eq!([mb(0), mb(1), mb(one), mb(one + 1)], [0, 1, 1, 2]);
}

#[test]
fn our_own_process_reads_its_peak_working_set_and_commit() {
    let me = Process::to_measure(std::process::id()).expect("our own process opens");
    let peaks = of(&me).expect("its peaks");
    assert!(peaks.set_mb > 0 && peaks.commit_mb > 0, "{peaks:?}");
}

#[test]
fn a_row_runs_by_its_own_code_with_the_trials_room() {
    let row = &models().expect("the table loads").rows()[0];
    let tried = Tried::row(row, PathBuf::from(FOLDER));
    assert_eq!(tried.name, row.name);
    let (lang, code) = row.langs.iter().next().expect("a language");
    let model = tried
        .model(lang, CAP_MB)
        .expect("it knows its own language");
    assert_eq!((model.lang.as_str(), model.cpu_mb), (code.as_str(), CAP_MB));
    assert_eq!(model.file.expose(), &Path::new(FOLDER).join(&row.file));
    assert!(tried.model("zz", CAP_MB).is_none(), "a language it lacks");
}

#[test]
fn a_file_runs_by_the_code_its_facts_give_with_the_trials_room() {
    let tried = new_file();
    assert_eq!(tried.name, "new-model-Q8_0.gguf");
    let fr = tried.model("fr", CAP_MB).expect("French");
    assert_eq!((fr.lang.as_str(), fr.cpu_mb), ("fr-FR", CAP_MB));
    assert_eq!(fr.runner, "transcribe");
    assert!(tried.model("ar", CAP_MB).is_none(), "its facts lack Arabic");
}

#[test]
fn a_trial_asks_a_card_for_the_least_the_port_takes() {
    let card = CardId::new("Vulkan1").expect("a card id");
    let row = &models().expect("the table loads").rows()[0];
    let (lang, _) = row.langs.iter().next().expect("a language");
    let model = Tried::row(row, PathBuf::from(FOLDER)).model(lang, CAP_MB);
    let used = least(&card);
    assert_eq!(used.id, card);
    let settings = VoiceSettings::from_defaults().expect("the defaults");
    assert_eq!(
        settings.ask(model, Some(used)).check(),
        Ok(()),
        "the port takes it"
    );
}
