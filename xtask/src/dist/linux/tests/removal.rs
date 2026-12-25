//! The removal, of either way, and what it must leave alone.

use super::pc::Pc;
use super::*;

#[test]
fn only_the_persons_data_stays() {
    let pc = Pc::new("home");
    let own = [
        pc.write(".local/share/KeyXtend/settings.toml", "mine"),
        pc.write(".local/share/applications/other.desktop", "other"),
        pc.write(".local/bin/other", "other"),
    ];
    let before = pc.listed();
    assert_eq!(pc.run(&[]).code, 0);
    let program = pc.root().join("bin/keyxtend");
    let start = format!("[Desktop Entry]\nTryExec={}\n", program.display());
    pc.write(".config/autostart/keyxtend.desktop", &start);
    let done = pc.remove();
    let want = format!(
        "Removing KeyXtend...\nKeyXtend is removed.\n\
         Your settings and saved data stay here, in case you come back:\n  \
         {}/.local/share/KeyXtend\n",
        pc.home.display()
    );
    assert_eq!((done.code, done.said), (0, want));
    let mut after = pc.listed();
    assert!(after.remove(".config") && after.remove(".config/autostart"));
    assert_eq!(after, before);
    assert!(own.iter().all(|f| f.exists()));
}

/// The website's command does the same with the word behind it, and a second time there is nothing to do.
#[test]
fn the_websites_script_removes_too_and_says_when_nothing_is_there() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    pc.without("curl");
    assert_eq!(pc.run(&["--remove"]).code, 0);
    assert_eq!(pc.listed(), BTreeSet::new());
    let done = pc.run(&["--remove"]);
    assert_eq!(
        (done.code, done.said.as_str()),
        (18, "KeyXtend is not installed here.\n")
    );
}

/// Another program's start, or one of another copy, is not ours to end.
#[test]
fn a_start_of_another_copy_stays() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let start = pc.write(
        ".config/autostart/keyxtend.desktop",
        "TryExec=/usr/bin/keyxtend\n",
    );
    assert_eq!(pc.remove().code, 0);
    assert!(start.exists());
}

#[test]
fn the_package_goes_by_apt() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&[]).code, 0);
    let data = pc.write(".local/share/KeyXtend/settings.toml", "mine");
    let done = pc.run(&["--remove"]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(pc.log().contains("remove -y keyxtend"), "{}", pc.log());
    assert!(
        done.said.ends_with("/home/.local/share/KeyXtend\n"),
        "{}",
        done.said
    );
    assert!(data.exists());
}

/// A copy that ran in the folder when the package took its place has nothing behind it any more.
#[test]
fn the_packages_removal_ends_the_folders_old_copy_too() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&["--folder"]).code, 0);
    let mut copy = pc.start();
    assert_eq!(pc.run(&[]).code, 0);
    assert!(copy.runs());
    assert_eq!(pc.run(&["--remove"]).code, 0);
    assert!(copy.ended());
}

#[test]
fn without_an_administrator_the_package_stays_and_its_command_is_told() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&[]).code, 0);
    pc.stand_in("sudo", "#!/bin/sh\nexit 1\n");
    let done = pc.run(&["--remove"]);
    assert_eq!(done.code, 22, "{}", done.said);
    assert!(
        done.said
            .ends_with("with this command:\n  sudo apt remove keyxtend\n"),
        "{}",
        done.said
    );
}

/// The password comes before the last copy ends, as it may be typed with it.
#[test]
fn the_mouse_rule_goes_with_the_administrator_or_its_command_is_told() {
    let pc = Pc::with_apt();
    let rule = pc.at("rule");
    assert_eq!(pc.run(&["--folder"]).code, 0);
    std::fs::write(&rule, "").unwrap();
    let done = pc.remove();
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(!rule.exists() && done.said.contains("you may see nothing while you type it"));

    let pc = Pc::new("home");
    let rule = pc.at("rule");
    assert_eq!(pc.run(&[]).code, 0);
    std::fs::write(&rule, "").unwrap();
    let done = pc.remove();
    assert_eq!(done.code, 0, "{}", done.said);
    let told = format!(
        "with this command:\n  su - -c 'rm {}'\nKeyXtend is removed.\n",
        rule.display()
    );
    assert!(rule.exists() && done.said.contains(&told), "{}", done.said);
}
