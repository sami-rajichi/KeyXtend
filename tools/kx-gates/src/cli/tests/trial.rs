//! Tests of G22 bench's trial on the command line: `--model` with or without `--device`, and what it refuses.

use super::super::*;
use super::args;

/// The first row's id in the compiled-in models table.
fn row_id() -> String {
    let table = kx_mod_voice::models::table().expect("the table loads");
    table.rows()[0].id.clone()
}

#[test]
fn g22s_bench_runs_a_trial_of_a_row_or_a_file_on_the_processor_or_one_card() {
    let id = row_id();
    let row = parse(&args(&format!("g22 bench --model {id}"))).expect("a row");
    let on_cpu = Trial {
        model: TrialModel::Row(id.clone()),
        device: DevicePick::Cpu,
    };
    assert_eq!(trial(&row), Ok(Some(on_cpu)));
    let file = r"E:\models\new-model-Q8_0.gguf";
    for line in [
        format!("g22 bench --model {file} --device Vulkan1"),
        format!("g22 bench --device Vulkan1 --model {file}"),
    ] {
        let a = parse(&args(&line)).expect(&line);
        let tried = trial(&a).expect("a trial").expect("named");
        assert_eq!(tried.model, TrialModel::File(file.into()), "{line}");
        assert_eq!(Some(tried.device), DevicePick::parse("Vulkan1"), "{line}");
    }
    let plain = parse(&args("g22 bench")).expect("the plain bench");
    assert_eq!(trial(&plain), Ok(None));
    let product = parse(&args("g22 keyxtend --device Vulkan1")).expect("parses");
    assert_eq!(trial(&product), Ok(None), "the product's pick is no trial");
}

#[test]
fn a_trial_refuses_a_device_alone_automatic_or_a_model_it_cannot_name() {
    let id = row_id();
    let flag = g22::MODEL_FLAG;
    let one_line = [
        "g22 bench --device cpu".to_owned(),
        format!("g22 bench --model {id} --device auto"),
        "g22 bench --model no-such-row".to_owned(),
        r"g22 bench --model models\new.gguf".to_owned(),
        r"g22 bench --model E:\models\new.txt".to_owned(),
    ];
    for bad in &one_line {
        let e = parse(&args(bad)).expect_err(bad);
        assert!(!e.contains('\n'), "{bad}: {e}");
    }
    let unknown = [
        format!("g22 keyxtend {flag} {id}"),
        format!("g22 staged {flag} {id}"),
        format!("g19 keyxtend {flag} {id}"),
    ];
    for bad in &unknown {
        let e = parse(&args(bad)).expect_err(bad);
        assert!(e.starts_with("unknown option"), "{bad}: {e}");
    }
    assert!(
        parse(&args("g22 bench --model")).is_err(),
        "a flag without its value"
    );
}
