//! Both programs keep their crash reports private before any other step, so no step can crash with its memory in one.

/// What both programs call first.
const FIRST: &str = "private_crashes()";

/// The first line of code in the `main` of the program whose source is `main`.
fn first_step(main: &str) -> &str {
    let body = main
        .split_once("fn main()")
        .and_then(|(_, b)| b.split_once('{'));
    let (_, body) = body.unwrap_or_default();
    let code = |l: &&str| !l.is_empty() && !l.starts_with("//") && !l.starts_with("#[");
    body.lines().map(str::trim).find(code).unwrap_or_default()
}

#[test]
fn the_app_keeps_its_crash_reports_private_first() {
    let step = first_step(include_str!("../../src/main.rs"));
    assert!(step.contains(FIRST), "{step}");
}

#[test]
fn the_worker_keeps_its_crash_reports_private_first() {
    let step = first_step(include_str!("../../../keyxtend-worker/src/main.rs"));
    assert!(step.contains(FIRST), "{step}");
}
