//! Each way in: the folder, the package, an update, and what a person reads.

use super::pc::Pc;
use super::*;
use crate::dist::app::written;

/// What the folder way leaves in a home, beside the folder itself.
const OUTSIDE: [&str; 4] = [
    ".local/bin/keyxtend",
    ".local/share/applications/keyxtend.desktop",
    ".local/share/applications/keyxtend-settings.desktop",
    ".local/share/icons/hicolor/16x16/apps/keyxtend.png",
];

#[test]
fn without_apt_it_goes_into_the_persons_own_folder() {
    let pc = Pc::new("home");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    let listed = pc.listed();
    for place in OUTSIDE {
        assert!(listed.contains(place), "{place} is not in {listed:?}");
    }
    let link = std::fs::read_link(pc.home.join(OUTSIDE[0])).unwrap();
    assert_eq!(link, pc.root().join("bin/keyxtend"));
    let hidden = listed.iter().find(|p| p.starts_with(".local/opt/."));
    assert_eq!(hidden, None, "the work folder is gone");
    let root = pc.root();
    let want = format!(
        "Downloading KeyXtend 0.9.11-test...\nInstalling KeyXtend in your own folder...\n\
         KeyXtend 0.9.11-test is installed.\nTo remove KeyXtend later, run this:\n  \
         sh '{}/install.sh' --remove\n\
         To start it, open the applications menu and choose KeyXtend.\n",
        root.display()
    );
    assert_eq!(done.said, want);
    assert!(
        pc.log().contains(
            "curl --proto =https --fail --location --connect-timeout 30 --speed-limit 1 --speed-time 30 "
        ),
        "{}",
        pc.log()
    );
}

/// A home may have a name with anything a shell, a menu entry or a pattern reads as more than a letter.
#[test]
fn a_home_with_an_odd_name_works_from_end_to_end() {
    for name in ["my home", "a$b`c%d\"e\\f'g&h|i*j", "منزل"] {
        let pc = Pc::new(name);
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{name}: {}", done.said);
        let program = pc.root().join("bin/keyxtend");
        let entry = std::fs::read_to_string(pc.home.join(OUTSIDE[1])).unwrap();
        let signed = written::entry(
            "TryExec={program}\nExec={exec}\n",
            &std::collections::BTreeMap::new(),
            program.to_str().unwrap(),
        );
        let want = signed.replace(" --sign-in", "");
        assert!(entry.contains(&want), "{want} is not in {entry}");
        let settings = std::fs::read_to_string(pc.home.join(OUTSIDE[2])).unwrap();
        let want = signed.replace("--sign-in", "--settings");
        assert!(settings.contains(&want), "{want} is not in {settings}");
        let done = pc.remove();
        assert_eq!(done.code, 0, "{name}: {}", done.said);
        assert_eq!(pc.listed(), BTreeSet::new(), "{name}");
    }
}

#[test]
fn the_folders_a_person_chose_for_data_count() {
    let mut pc = Pc::new("home");
    let data = pc.home.join("data").to_str().unwrap().to_owned();
    pc.set("XDG_DATA_HOME", &data);
    assert_eq!(pc.run(&[]).code, 0);
    assert!(pc.listed().contains("data/applications/keyxtend.desktop"));
    pc.set("XDG_DATA_HOME", "data");
    assert_eq!(pc.run(&[]).code, 0);
    assert!(pc.listed().contains(OUTSIDE[1]), "only a whole path counts");
}

#[test]
fn wget_does_where_curl_is_not_and_wget2_too() {
    let (old, new) = ("--show-progress", "--force-progress");
    let hard = format!("{new} --https-enforce=hard");
    for (words, refused, plain) in [(old, new, " by http://127.0.0.1:9"), (&hard, old, "")] {
        let pc = Pc::new("home");
        pc.with_wget(refused);
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{}", done.said);
        let from = "https://github.com/";
        let asked = format!(
            "wget --quiet {words} --tries=1 --timeout=30 --output-document=k.tar.xz {from}"
        );
        let log = pc.log();
        assert!(log.starts_with(&asked), "{log}");
        assert!(
            log.trim_end().ends_with(&format!("k.tar.xz{plain}")),
            "{log}"
        );
    }
}

#[test]
fn a_command_of_the_same_name_stays_the_persons() {
    let pc = Pc::new("home");
    let own = pc.write(OUTSIDE[0], "mine");
    assert_eq!(pc.run(&[]).code, 0);
    assert_eq!(pc.remove().code, 0);
    assert_eq!(std::fs::read_to_string(own).unwrap(), "mine");
}

/// The old copy goes on, and the kernel shows it as a program of the same place whose file is gone: a new start knows
/// it by that, and so does the removal.
#[test]
fn an_update_leaves_a_running_copy_running() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let before = pc.listed();
    let mut copy = pc.start();
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(
        done.said.contains("If KeyXtend is open, it goes on"),
        "{}",
        done.said
    );
    assert_eq!(pc.listed(), before);
    let gone = format!("{}/bin/keyxtend (deleted)", pc.root().display());
    assert!(copy.runs());
    assert_eq!(copy.program(), gone);
    assert_eq!(pc.remove().code, 0);
    assert!(copy.ended(), "the removal ends it");
}

/// A run that the power ended left its hidden folder, which nobody would ever find.
#[test]
fn the_next_run_clears_what_a_cut_one_left() {
    let pc = Pc::new("home");
    pc.write(".local/opt/.keyxtend.run.1-1/k.tar.xz", "half");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    let listed = pc.listed();
    let hidden = listed.iter().find(|p| p.starts_with(".local/opt/."));
    assert_eq!(hidden, None);
}

/// What an older version showed and the new one does not has no place in the menu.
#[test]
fn an_update_takes_away_what_the_new_version_lacks() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let old = "icons/hicolor/8x8/apps/keyxtend.png";
    pc.write(&format!(".local/opt/keyxtend/share/{old}"), "");
    let shown = pc.write(&format!(".local/share/{old}"), "");
    assert_eq!(pc.run(&[]).code, 0);
    assert!(!shown.exists());
    assert!(pc.listed().contains(OUTSIDE[3]));
}

#[test]
fn with_apt_the_system_installs_the_package() {
    let pc = Pc::with_apt();
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    let want = "Downloading KeyXtend 0.9.11-test...\nInstalling KeyXtend for everyone on this PC...\n\
                If your system asks for your password, you may see nothing while you type it.\n\
                If you have no keyboard, open your desktop's own on-screen keyboard first.\n\
                KeyXtend 0.9.11-test is installed.\nTo remove KeyXtend later, run this:\n  \
                sudo apt remove keyxtend\n\
                To start it, open the applications menu and choose KeyXtend.\n";
    assert_eq!(done.said, want);
    assert_eq!(pc.listed(), BTreeSet::new(), "nothing goes into the home");
    let log = pc.log();
    assert!(
        log.contains("apt-get -qq -o DPkg::Lock::Timeout=120 install -y /"),
        "{log}"
    );
    assert!(log.contains("rights 644\nrights 755\n"), "{log}");
    assert!(std::fs::read_dir(pc.at("tmp")).unwrap().next().is_none());
}

/// Never two copies: the package takes the folder's place, with the start at sign-in that hides the package's.
#[test]
fn the_package_takes_the_folders_place() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&["--folder"]).code, 0);
    let program = pc.root().join("bin/keyxtend");
    let start = format!("[Desktop Entry]\nTryExec={}\n", program.display());
    let start = pc.write(".config/autostart/keyxtend.desktop", &start);
    let data = pc.write(".local/share/KeyXtend/settings.toml", "mine");
    let mut copy = pc.start();
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(!pc.root().exists() && !start.exists() && data.exists());
    let moved = "quit it, then start it again. Its files have moved";
    let one = done.said.contains(moved) && !done.said.contains("it goes on as it is");
    assert!(one, "{}", done.said);
    assert!(!pc.listed().iter().any(|p| OUTSIDE.contains(&p.as_str())));
    assert!(copy.runs(), "no way in ends a person's keyboard");
}

/// A start the person turned off in their desktop's page would come back by the package's own.
#[test]
fn a_start_that_was_turned_off_stays_off_with_the_package() {
    for off in ["Hidden=true", "X-GNOME-Autostart-enabled=false"] {
        let pc = Pc::with_apt();
        assert_eq!(pc.run(&["--folder"]).code, 0);
        let program = pc.root().join("bin/keyxtend");
        let text = format!("[Desktop Entry]\nTryExec={}\n{off}\n", program.display());
        let start = pc.write(".config/autostart/keyxtend.desktop", &text);
        assert_eq!(pc.run(&[]).code, 0);
        assert!(start.exists(), "{off}");
    }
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
    assert!(pc.root().exists());
    assert!(std::fs::read_dir(pc.at("tmp")).unwrap().next().is_none());
}

/// The desktop's language, English for any other, and for Arabic on a text screen, which cannot write it.
#[test]
fn it_speaks_the_systems_language() {
    let mut pc = Pc::new("home");
    for (lang, term, want) in [
        ("fr_FR.UTF-8", "xterm", "KeyXtend n'est pas installé ici.\n"),
        (
            "ar_TN.UTF-8",
            "xterm",
            "لا توجد نسخة من KeyXtend مثبّتة هنا.\n",
        ),
        ("ar_TN.UTF-8", "linux", "KeyXtend is not installed here.\n"),
        ("de_DE.UTF-8", "xterm", "KeyXtend is not installed here.\n"),
        ("C", "xterm", "KeyXtend is not installed here.\n"),
        ("", "", "KeyXtend is not installed here.\n"),
    ] {
        pc.set("LANG", lang);
        pc.set("TERM", term);
        assert_eq!(pc.run(&["--remove"]).said, want, "{lang}");
    }
    pc.set("LC_ALL", "fr");
    assert!(pc.run(&["--remove"]).said.contains("n'est pas"));
}

/// A desktop without one library says its name, as nobody without rights can be asked to look for it.
#[test]
fn a_missing_library_is_named() {
    let pc = Pc::new("home");
    pc.stand_in("ldd", "#!/bin/sh\nprintf '\\tlibxkbcommon-x11.so.0 => not found\\n\\tlibc.so.6 => /lib/libc.so.6\\n'\n");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(
        done.said
            .contains("package manager:\n  libxkbcommon-x11\nTo remove"),
        "{}",
        done.said
    );
}
