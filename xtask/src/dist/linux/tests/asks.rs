//! The administrator's password: when a person reads of it, and what follows when it is refused.

use super::pc::Pc;

/// The words before a password come with each question sudo really has, one after a long download too, and else never.
#[test]
fn a_password_is_told_of_only_when_the_system_asks() {
    let told = |pc: &Pc| {
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{}", done.said);
        done.said
            .matches("you may see nothing while you type it")
            .count()
    };
    let pc = Pc::with_apt();
    assert_eq!(told(&pc), 1);
    assert_eq!(told(&pc), 0, "the last one still counts");
    let curl = std::fs::read_to_string(pc.at("bin/curl")).unwrap();
    pc.stand_in("curl", &format!("{curl}/usr/bin/rm -f \"$PASS\"\n"));
    assert_eq!(told(&pc), 1, "it ran out during the download");
    for old in ["log", "pass"] {
        std::fs::remove_file(pc.at(old)).unwrap();
    }
    assert_eq!(told(&pc), 2, "a question before and one after it");
    let log = pc.log();
    let order: Vec<&str> = log
        .lines()
        .filter_map(|l| l.split(' ').next())
        .filter(|w| ["sudo", "curl"].contains(w))
        .collect();
    assert_eq!(order, ["sudo", "curl", "sudo"], "{log}");
}

/// Sudo may keep a log of what a command could read, and then reads that itself: the question whether it will ask must
/// leave the rule's removal its text.
#[test]
fn the_look_whether_sudo_asks_reads_nothing_of_the_step_after_it() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&["--folder"]).code, 0);
    std::fs::write(pc.at("rule"), "").unwrap();
    let sudo = std::fs::read_to_string(pc.at("bin/sudo")).unwrap();
    let logs = sudo.replacen('\n', "\n[ \"$1\" != -n ] || cat >/dev/null\n", 1);
    pc.stand_in("sudo", &logs);
    let done = pc.run(&["--remove"]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(!pc.at("rule").exists(), "{}", done.said);
}

#[test]
fn a_refused_password_leads_to_the_persons_own_folder() {
    let pc = Pc::with_apt();
    pc.stand_in("sudo", "#!/bin/sh\nexit 1\n");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(
        done.said
            .contains("so it goes into your own folder instead."),
        "{}",
        done.said
    );
    assert!(!pc.log().contains("k.deb"), "no download goes unused");
    assert!(pc.root().exists());
    assert!(std::fs::read_dir(pc.at("tmp")).unwrap().next().is_none());
}
