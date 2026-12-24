//! The run's rules over a stand-in PC: the order of the steps, the key's end right after the signature, a failure at
//! any step taking the run back, a second run replacing the first, and a removal leaving nothing of ours.

use super::*;
use crate::uiaccess::switch::OURS;
use crate::uiaccess::tests::made::with_manifest;
use standin::{ALL, NO, Standin, Step};
use std::path::PathBuf;
use table::TABLE;

mod standin;

fn table() -> Table {
    TABLE.clone().unwrap()
}

/// The helper's folder.
fn folder() -> PathBuf {
    PathBuf::from("pf").join("KeyXtend")
}

/// A PC whose program is the unswitched one the installer brings.
fn pc() -> (Standin, PathBuf, PathBuf) {
    let t = table();
    let (program, copy) = (
        folder().join(&t.files.program),
        folder().join(&t.files.copy),
    );
    let mut pc = Standin::default();
    pc.files.insert(program.clone(), with_manifest(OURS));
    (pc, program, copy)
}

#[test]
fn full_powers_trust_one_certificate_and_put_the_signed_program_in_place() {
    let (mut pc, program, copy) = pc();
    assert_eq!(sign(&mut pc, &folder(), &table()), Ok(()));
    assert_eq!(pc.heard, ALL);
    let placed = &pc.files[&program];
    assert!(placed.ends_with(&Standin::seal(1)));
    assert_eq!(
        switch::asks(placed),
        Ok(true),
        "the signed program asks for uiAccess"
    );
    assert_eq!((pc.trusted.as_slice(), pc.key), ([1].as_slice(), false));
    assert!(!pc.files.contains_key(&copy) && pc.held.is_none());
}

#[test]
fn any_failure_after_the_first_change_leaves_the_simple_program_and_nothing_of_the_run() {
    let faults = [
        (Step::Make, Fault::Key(NO)),
        (Step::Trust, Fault::Trust(NO)),
        (Step::Copy, Fault::Copy(NO)),
        (Step::Sign, Fault::Sign(NO)),
        (Step::Check, Fault::Check(NO)),
        (Step::Place, Fault::Copy(NO)),
    ];
    for (step, fault) in faults {
        let (mut pc, program, _) = pc();
        pc.fail = Some(step);
        assert_eq!(sign(&mut pc, &folder(), &table()), Err(fault), "{step:?}");
        assert!(
            pc.files[&program] == with_manifest(OURS),
            "{step:?}: the program stayed"
        );
        assert!(
            pc.trusted.is_empty() && !pc.key && pc.held.is_none(),
            "{step:?}"
        );
        assert_eq!(pc.heard.last(), Some(&Step::Undo), "{step:?}");
    }
}

#[test]
fn the_key_ends_right_after_the_signature_whether_it_worked_or_not() {
    for fail in [None, Some(Step::Sign)] {
        let (mut pc, ..) = pc();
        pc.fail = fail;
        let _ = sign(&mut pc, &folder(), &table());
        let at = pc.heard.iter().position(|s| *s == Step::Sign).unwrap();
        assert_eq!(pc.heard[at + 1], Step::Destroy, "{fail:?}");
    }
}

#[test]
fn a_program_the_switch_refuses_changes_nothing_not_even_an_earlier_certificate() {
    let (mut pc, program, _) = pc();
    pc.trusted.push(9);
    let asks = with_manifest(OURS.replace(r#"uiAccess="false""#, r#"uiAccess="true" "#));
    for (bytes, why) in [
        (asks, Refusal::On),
        (b"no program".to_vec(), Refusal::Damaged),
    ] {
        pc.files.insert(program.clone(), bytes);
        pc.heard.clear();
        assert_eq!(sign(&mut pc, &folder(), &table()), Err(Fault::Refused(why)));
        assert_eq!(
            (pc.heard.as_slice(), pc.trusted.as_slice()),
            ([Step::Read].as_slice(), [9].as_slice())
        );
    }
}

#[test]
fn a_running_or_missing_program_is_refused_before_any_change() {
    let (mut pc, program, _) = pc();
    pc.running = true;
    assert_eq!(sign(&mut pc, &folder(), &table()), Err(Fault::InUse));
    pc.running = false;
    pc.files.remove(&program);
    assert_eq!(sign(&mut pc, &folder(), &table()), Err(Fault::Missing));
    assert_eq!(pc.heard, [Step::Read, Step::Read]);
}

#[test]
fn a_second_run_replaces_the_first_and_clears_what_a_stop_left() {
    let (mut pc, program, copy) = pc();
    sign(&mut pc, &folder(), &table()).unwrap();
    pc.files.insert(program.clone(), with_manifest(OURS));
    pc.files
        .insert(copy.clone(), b"a copy a stop left".to_vec());
    sign(&mut pc, &folder(), &table()).unwrap();
    assert_eq!(pc.trusted, [2], "only the second run's certificate");
    assert!(pc.files[&program].ends_with(&Standin::seal(2)));
    assert!(!pc.files.contains_key(&copy));
}

#[test]
fn a_removal_leaves_no_certificate_of_ours_and_no_copy_and_can_run_again() {
    let (mut pc, program, copy) = pc();
    sign(&mut pc, &folder(), &table()).unwrap();
    pc.files
        .insert(copy.clone(), b"a copy a stop left".to_vec());
    let signed = pc.files[&program].clone();
    let remove = [OsString::from(&table().switch.remove)];
    for _ in 0..2 {
        assert_eq!(run(&mut pc, &folder(), &remove, &table()), Ok(()));
        assert!(pc.trusted.is_empty() && !pc.files.contains_key(&copy));
    }
    assert!(
        pc.files[&program] == signed,
        "the program itself is the installer's to remove"
    );
}

#[test]
fn only_one_known_switch_from_an_administrator_in_program_files_runs() {
    let t = table();
    let word = |w: &str| OsString::from(w);
    let wrong: [Vec<OsString>; 4] = [
        vec![],
        vec![word(&t.switch.sign), word(&t.switch.remove)],
        vec![word("--Sign")],
        vec![word("sign")],
    ];
    for args in wrong {
        let (mut pc, ..) = pc();
        assert_eq!(
            run(&mut pc, &folder(), &args, &t),
            Err(Fault::Usage),
            "{args:?}"
        );
        assert_eq!(pc.heard, []);
    }
    let sign = [word(&t.switch.sign)];
    let (mut user, ..) = pc();
    user.user = true;
    assert_eq!(run(&mut user, &folder(), &sign, &t), Err(Fault::Admin));
    let (mut away, ..) = pc();
    away.elsewhere = true;
    assert_eq!(run(&mut away, &folder(), &sign, &t), Err(Fault::Folder));
    assert!(user.heard.is_empty() && away.heard.is_empty());
    let (mut pc, ..) = pc();
    assert_eq!(run(&mut pc, &folder(), &sign, &t), Ok(()));
    assert_eq!(pc.heard, ALL);
}

#[test]
fn the_run_works_in_the_real_folder_never_through_the_link_it_was_started_by() {
    let t = table();
    let (mut pc, program, _) = pc();
    let link = PathBuf::from("user").join("link");
    pc.real = Some(folder());
    let args = [OsString::from(&t.switch.sign)];
    assert_eq!(run(&mut pc, &link, &args, &t), Ok(()));
    assert!(pc.files[&program].ends_with(&Standin::seal(1)));
    assert!(pc.files.keys().all(|f| f.starts_with(folder())));
}

#[test]
fn a_folder_counts_inside_program_files_only_below_it() {
    let pf = PathBuf::from("drive").join("Program Files");
    let roots = [pf.clone()];
    assert!(inside(&pf.join("KeyXtend"), &roots));
    assert!(inside(
        &PathBuf::from("DRIVE")
            .join("program files")
            .join("KeyXtend"),
        &roots
    ));
    assert!(!inside(&pf, &roots), "the root itself");
    assert!(!inside(
        &PathBuf::from("drive")
            .join("Program Files2")
            .join("KeyXtend"),
        &roots
    ));
    assert!(!inside(
        &pf.join("..").join("Users").join("KeyXtend"),
        &roots
    ));
    assert!(!inside(&pf.join("KeyXtend"), &[] as &[PathBuf]));
}

#[test]
fn every_fault_ends_with_its_own_code_and_a_short_line_naming_no_path() {
    let t = table();
    let faults = [
        Fault::Usage,
        Fault::Admin,
        Fault::Folder,
        Fault::Missing,
        Fault::InUse,
        Fault::Refused(Refusal::On),
        Fault::Key(NO),
        Fault::Trust(NO),
        Fault::Copy(NO),
        Fault::Sign(NO),
        Fault::Check(NO),
        Fault::Stop,
    ];
    let mut codes: Vec<u8> = faults.iter().map(|f| f.code(&t.codes)).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), faults.len());
    assert!(!codes.contains(&t.codes.done));
    assert_eq!(
        Fault::Key(NO).to_string(),
        "the key or the certificate was not made (0xFFFFFFF9)"
    );
}
