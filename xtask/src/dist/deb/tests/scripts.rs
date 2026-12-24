//! The scripts the package manager runs as the administrator.

use super::*;

/// The step an install, a removal and the app's own setup share, from the app's table: udev reads its rules again and acts
/// on them.
fn apply() -> String {
    App::read("usr/bin", "keyxtend").unwrap().apply
}

#[test]
fn an_install_applies_the_rule_at_once() {
    let p = made();
    let script = control(&p, "postinst");
    let step = format!("[ -e /run/udev/control ]; then\n    {{ {}; }} ||", apply());
    assert!(script.contains(&step), "{script}");
    assert!(script.contains(r#"[ "$1" = configure ]"#), "{script}");
}

/// udev gives a device its old rights once more at the first event after the rule went, and Ubuntu 22.04's at every one,
/// so it is asked once and they are taken last, but for those another rule still gives.
#[test]
fn a_removal_takes_the_rules_rights_then_ends_the_running_copies() {
    let p = made();
    let script = control(&p, "postrm");
    let step = format!("apply() {{\n{}\n}}\n", apply());
    let steps = [
        r#"[ "$1" = remove ] || exit 0"#,
        &step,
        "[ -e /run/udev/control ]",
        "    apply || echo ",
        "for path in /dev/uinput $(udevadm trigger --dry-run --verbose --tag-match=keyxtend ",
        "grep -q '^CURRENT_TAGS=.*:uaccess:' ||\n",
        "setfacl -b ",
        "readlink",
        "kill ",
    ];
    let at = steps.map(|part| {
        let found = script.find(part);
        found.unwrap_or_else(|| panic!("no {part} in {script}"))
    });
    assert!(at.is_sorted(), "{at:?} in {script}");
    assert_eq!(script.matches("apply").count(), 2, "{script}");
    assert_eq!(script.matches("setfacl").count(), 1, "{script}");
}

/// Another program in that folder, or a container's own copy, still has its file, so it is not ours to end; whether it
/// ends the right ones is proven on the one command's removal, which runs the same step.
#[test]
fn a_removal_ends_only_programs_whose_file_is_gone() {
    let p = made();
    let script = control(&p, "postrm");
    assert!(
        script.contains(r#"in "$folder"/*"$end") kill "#),
        "{script}"
    );
    assert!(
        script.ends_with("\nends ' (deleted)' '/opt/keyxtend'\n"),
        "{script}"
    );
}

/// The package manager takes the system's own folder with the last program in it, so the script gives it back.
#[test]
fn a_removal_gives_back_the_folder_it_lay_in() {
    let p = made();
    let script = control(&p, "postrm");
    let line = "[ -d /opt ] || mkdir /opt 2>/dev/null || true\n";
    let back = script.find(line).expect(script);
    assert!(script.find(r#"[ "$1" = remove ] || exit 0"#).unwrap() < back);
}

/// No other script runs, so an update stops nothing, and none of them names a home folder or reads anything.
#[test]
fn the_two_scripts_read_nothing_and_name_no_home() {
    let p = made();
    let runs = |i: &Item| matches!(i.what, What::Script(_));
    let files: Vec<_> = p.control.iter().map(|i| (i.at.as_str(), runs(i))).collect();
    let want = [("control", false), ("postinst", true), ("postrm", true)];
    assert_eq!(files.len(), want.len());
    for (file, (name, runs)) in files.iter().zip(want) {
        assert_eq!(*file, (format!("DEBIAN/{name}").as_str(), runs));
    }
    for name in ["postinst", "postrm"] {
        let script = control(&p, name);
        assert!(script.starts_with("#!/bin/sh\n") && script.contains("\nset -e\n"));
        assert!(!script.contains('\r'), "{name}");
        for word in ["HOME", "/home", ".local", ".config", "read ", "rm ", "@"] {
            assert!(!script.contains(word), "{name}: {word}");
        }
    }
}
