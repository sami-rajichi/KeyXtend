//! Where each file of the package goes.

use super::*;

#[test]
fn the_stage_lies_in_its_folder_and_only_the_programs_run() {
    let p = made();
    for (at, runs) in [
        ("opt/keyxtend/bin/keyxtend", true),
        ("opt/keyxtend/bin/keyxtend-worker", true),
        ("opt/keyxtend/bin/libggml.so.1", false),
        ("opt/keyxtend/bin/licenses/README.txt", false),
        ("opt/keyxtend/lib/libQt6Core.so.6", false),
    ] {
        match item(&p, at) {
            What::File { runs: got, .. } => assert_eq!(*got, runs, "{at}"),
            other => panic!("{at}: {other:?}"),
        }
    }
}

#[test]
fn what_desktops_read_lies_where_they_look_and_nowhere_else() {
    let p = made();
    for at in [
        "usr/share/applications/keyxtend.desktop",
        "usr/share/applications/keyxtend-settings.desktop",
        "usr/share/icons/hicolor/16x16/apps/keyxtend.png",
    ] {
        assert!(matches!(item(&p, at), What::File { runs: false, .. }));
    }
    let twice = |i: &&Item| i.at.starts_with("opt/keyxtend/share/") && i.at.contains("icons");
    assert_eq!(p.items.iter().find(twice), None);
}

#[test]
fn the_program_is_a_command_through_a_link() {
    let link = What::Link("/opt/keyxtend/bin/keyxtend".into());
    assert_eq!(item(&made(), "usr/bin/keyxtend"), &link);
}

#[test]
fn the_mouse_rule_is_the_setups_own() {
    let p = made();
    let rule = text(&p, "usr/lib/udev/rules.d/70-keyxtend-input.rules");
    assert!(rule.contains(r#"ENV{ID_INPUT_MOUSE}=="1""#), "{rule}");
    assert!(rule.starts_with("# KeyXtend") && rule.ends_with("\"\n"));
    assert_eq!(rule.lines().count(), 3);
}

/// A file in `/etc` would stay after a removal, so a link there names one in the package's own folder.
#[test]
fn everyones_start_at_sign_in_goes_with_the_package() {
    let p = made();
    let real = "opt/keyxtend/share/autostart/keyxtend.desktop";
    let link = What::Link(format!("/{real}"));
    assert_eq!(item(&p, "etc/xdg/autostart/keyxtend.desktop"), &link);
    let entry = text(&p, real);
    assert!(entry.contains("\nTryExec=/usr/bin/keyxtend\n"), "{entry}");
    let exec = "\nExec=\"/usr/bin/keyxtend\" --sign-in\n";
    assert!(entry.contains(exec), "{entry}");
    for shown in ["Icon=keyxtend", "Comment=On-screen keyboard"] {
        assert!(entry.lines().any(|l| l == shown), "{entry}");
    }
    let etc = |i: &&Item| i.at.starts_with("etc/") && !matches!(i.what, What::Link(_));
    assert_eq!(p.items.iter().find(etc), None);
}

#[test]
fn the_agreements_lie_among_the_notices() {
    let p = made();
    for lang in ["en", "fr", "ar"] {
        let at = format!("opt/keyxtend/bin/licenses/agreement-{lang}.txt");
        let draft = root().join("packaging").join("agreement");
        let draft = std::fs::read_to_string(draft.join(lang).with_extension("md")).unwrap();
        assert_eq!(text(&p, &at), draft.replace("\r\n", "\n"));
    }
}

#[test]
fn each_place_holds_one_thing_under_a_plain_path() {
    let p = made();
    let mut places: Vec<&str> = p.items.iter().map(|i| i.at.as_str()).collect();
    assert!(places.iter().all(|at| paths::is_relative_plain(at)));
    places.sort_unstable();
    let all = places.len();
    places.dedup();
    assert_eq!(places.len(), all);
}
