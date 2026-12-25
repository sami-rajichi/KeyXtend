//! The cargo-deny steps, in order, with no process started.

use super::super::*;

#[test]
fn all_steps_succeed_and_run_in_order() {
    let mut calls: Vec<String> = Vec::new();
    let result = run_steps(|args| {
        calls.push(args.join(" "));
        Ok(true)
    });
    assert_eq!(result, Ok(()));
    assert_eq!(calls, vec!["deny check licenses", "deny list"]);
}

#[test]
fn first_step_failing_stops_the_run_before_the_second() {
    let mut calls: Vec<String> = Vec::new();
    let result = run_steps(|args| {
        calls.push(args.join(" "));
        Ok(false)
    });
    assert_eq!(
        result,
        Err(LicenceError::Failed {
            step: "deny check licenses".to_string()
        })
    );
    assert_eq!(calls, vec!["deny check licenses"]);
}

#[test]
fn a_step_that_cannot_start_names_itself_in_the_error() {
    let result = run_steps(|_| Err("no such file".to_string()));
    assert_eq!(
        result,
        Err(LicenceError::Spawn {
            step: "deny check licenses".to_string(),
            reason: "no such file".to_string(),
        })
    );
}
