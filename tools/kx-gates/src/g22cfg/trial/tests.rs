//! Tests of G22 bench's trial: the model `--model` names, the pair it makes with `--device`, and the memory rule.

use kx_mod_voice::models::table;

use super::*;

/// The rule as `models.toml`'s header states it, with a room for the job.
const RULE: TrialRule = TrialRule {
    margin_pct: 25,
    step_mb: 64,
    cap_mb: 16_384,
};

/// A model file's full path, an example drive path.
const FILE: &str = r"E:\models\new-model-Q8_0.gguf";

/// The first row's id in the compiled-in models table.
fn row_id() -> String {
    table().expect("the table loads").rows()[0].id.clone()
}

/// The shipped trial rule.
fn shipped() -> TrialRule {
    crate::config::load()
        .expect("the settings load")
        .g22_bench
        .trial
}

#[test]
fn a_rows_id_or_a_model_files_full_path_names_the_model() {
    let id = row_id();
    assert_eq!(model_arg(&id), Ok(TrialModel::Row(id.clone())));
    assert_eq!(model_arg(FILE), Ok(TrialModel::File(FILE.into())));
    let upper = r"E:\models\NEW.GGUF";
    assert_eq!(
        model_arg(upper),
        Ok(TrialModel::File(upper.into())),
        "any case"
    );
}

#[test]
fn anything_else_is_refused_in_one_line_naming_the_flag() {
    let bad = [
        "",
        "no-such-row",
        r"models\new.gguf",
        r"E:\models\new.txt",
        r"E:\models\..\new.gguf",
        r"E:\models\",
    ];
    for value in bad {
        let e = model_arg(value).expect_err(value);
        assert!(e.contains(MODEL_FLAG) && !e.contains('\n'), "{value}: {e}");
    }
}

#[test]
fn a_trial_runs_on_the_processor_unless_a_card_is_named() {
    let row = TrialModel::Row(row_id());
    let card = DevicePick::parse("Vulkan1").expect("a card");
    let on = |device: Option<DevicePick>| trial_of(Some(row.clone()), device);
    let cpu = Trial {
        model: row.clone(),
        device: DevicePick::Cpu,
    };
    assert_eq!(on(None), Ok(Some(cpu.clone())));
    assert_eq!(on(Some(DevicePick::Cpu)), Ok(Some(cpu)));
    let carded = on(Some(card.clone())).expect("a card run");
    assert_eq!(carded.map(|t| t.device), Some(card));
    assert_eq!(trial_of(None, None), Ok(None), "the plain bench");
}

#[test]
fn a_device_without_a_model_or_automatic_is_refused_in_one_line() {
    let alone = trial_of(None, Some(DevicePick::Cpu)).expect_err("no model");
    assert!(
        alone.contains(MODEL_FLAG) && !alone.contains('\n'),
        "{alone}"
    );
    let row = TrialModel::Row(row_id());
    let auto = trial_of(Some(row), Some(DevicePick::Auto)).expect_err("auto");
    assert!(auto.contains(DEVICE_FLAG) && !auto.contains('\n'), "{auto}");
}

#[test]
fn a_need_is_the_peak_plus_the_margin_rounded_up_to_the_step() {
    for (peak, need) in [
        (0, 0),
        (1, 64),
        (51, 64),
        (52, 128),
        (1_024, 1_280),
        (1_025, 1_344),
        (1_075, 1_344),
        (1_076, 1_408),
    ] {
        assert_eq!(RULE.need_mb(peak), need, "{peak} MB");
    }
    assert_eq!(RULE.need_mb(u32::MAX), u32::MAX, "held at the top");
}

#[test]
fn a_rows_cpu_memory_takes_the_larger_of_working_set_and_commit() {
    assert_eq!(RULE.cpu_mb(1_075, 900), 1_344, "the working set");
    assert_eq!(RULE.cpu_mb(900, 1_075), 1_344, "the commit");
    assert_eq!(RULE.cpu_mb(1_076, 1_075), 1_408);
}

#[test]
fn the_shipped_rule_is_the_one_the_models_table_states() {
    let rule = shipped();
    assert_eq!(rule.check(), Ok(()));
    let header = include_str!("../../../../../crates/kx-mod-voice/models.toml");
    let said = format!(
        "plus {} %, rounded up to {} MB",
        rule.margin_pct, rule.step_mb
    );
    assert!(header.contains(&said), "{said}");
}

#[test]
fn a_bad_rule_is_refused_naming_its_key() {
    let bad: [fn(&mut TrialRule); 3] = [
        |r| r.step_mb = 0,
        |r| r.cap_mb = 0,
        |r| r.cap_mb = SpeechModel::CPU_MB.end() + 1,
    ];
    for (i, spoil) in bad.iter().enumerate() {
        let mut rule = RULE;
        spoil(&mut rule);
        let e = rule.check().expect_err(&format!("case {i}"));
        assert!(e.starts_with("g22_bench.trial."), "{e}");
    }
}
