//! Each reason to stop, which changes nothing: a PC that does not fit, a file that is not ours, and a step that fails.

use super::pc::{Done, Pc};
use super::*;

/// Fails where the new copy would take its place.
const LAST_MV: &str = "#!/bin/sh\ncase \"$*\" in\n*/keyxtend' '*/opt/keyxtend) exit 1 ;;\nesac\nexec /usr/bin/mv \"$@\"\n";

/// Fails unless `done` ended with `code`, said `words`, and left the home of `pc` with `listed`.
fn stopped(pc: &Pc, done: &Done, code: i32, words: &str, listed: &BTreeSet<String>) {
    assert_eq!(done.code, code, "{}", done.said);
    assert!(done.said.contains(words), "{}", done.said);
    assert_eq!(&pc.listed(), listed, "{}", done.said);
}

#[test]
fn a_pc_that_does_not_fit_is_told_why_before_any_download() {
    let says = |text: &str| format!("#!/bin/sh\n{text}\n");
    let cases: [(&str, String, i32, &str); 8] = [
        (
            "uname",
            says("echo aarch64"),
            10,
            "works only on a 64-bit Linux with an Intel or AMD",
        ),
        (
            "getconf",
            says("[ $1 = LONG_BIT ] && echo 32"),
            10,
            "works only on a 64-bit Linux with an Intel or AMD",
        ),
        (
            "getconf",
            says("[ $1 = LONG_BIT ] && echo 64 || echo glibc 2.31"),
            11,
            "needs glibc 2.35",
        ),
        ("getconf", says("exit 1"), 11, "or of another kind"),
        ("curl", String::new(), 12, "\n  wget\n"),
        ("tar", String::new(), 13, "\n  tar\n"),
        ("xz", String::new(), 13, "\n  xz\n"),
        ("sha256sum", String::new(), 14, "\n  sha256sum\n"),
    ];
    for (tool, text, code, words) in cases {
        let pc = Pc::new("home");
        if text.is_empty() {
            pc.without(tool);
        } else {
            pc.stand_in(tool, &text);
        }
        stopped(&pc, &pc.run(&[]), code, words, &BTreeSet::new());
        assert_eq!(pc.log(), "", "{tool}");
    }
}

#[test]
fn a_full_disk_stops_before_the_download() {
    let pc = Pc::new("home");
    let full = "#!/bin/sh\nprintf 'Filesystem 1024-blocks Used Available Capacity Mounted on\\n/dev/a b 9 8 1 99%% /my home\\n'\n";
    pc.stand_in("df", full);
    stopped(
        &pc,
        &pc.run(&[]),
        15,
        "not enough free space",
        &BTreeSet::new(),
    );
    assert_eq!(pc.log(), "");
}

#[test]
fn the_administrator_gets_no_folder_and_a_missing_home_stops() {
    let pc = Pc::new("home");
    pc.stand_in("id", "#!/bin/sh\necho 0\n");
    stopped(&pc, &pc.run(&[]), 16, "without sudo", &BTreeSet::new());
    let mut pc = Pc::new("home");
    for home in ["", "home", "/no/such/home", "/tmp/a\nb"] {
        pc.home = home.into();
        assert_eq!(pc.run(&[]).code, 23, "{home:?}");
    }
}

#[test]
fn a_word_it_does_not_know_and_the_kept_copy_install_nothing() {
    let pc = Pc::new("home");
    for args in [&["--help"][..], &["--folder", "--remove"], &[""]] {
        stopped(
            &pc,
            &pc.run(args),
            2,
            "second removes KeyXtend.\n  --folder\n  --remove\n",
            &BTreeSet::new(),
        );
    }
    let kept = with(|p| script::text(p, None)).unwrap();
    let done = pc.pipe(&kept, &[]);
    stopped(
        &pc,
        &done,
        3,
        "  https://sami-rajichi.github.io/KeyXtend/\n",
        &BTreeSet::new(),
    );
}

/// A wrong file and a cut one, by either program, on a new PC and over an older copy, for the folder and the package.
#[test]
fn a_file_that_is_not_ours_is_never_opened() {
    let cut = "#!/bin/sh\nfor word; do out=$last last=$word; done\nprintf half >\"${out#--output-document=}\"\nexit 18\n";
    for (tool, apt) in [("curl", false), ("wget", false), ("curl", true)] {
        let pc = if apt { Pc::with_apt() } else { Pc::new("home") };
        if tool == "wget" {
            pc.with_wget("--force-progress");
        }
        for old in [false, true] {
            if old {
                std::fs::write(pc.at("served/k.tar.xz"), "").unwrap();
                pc.write(".local/opt/keyxtend/bin/keyxtend", "old");
            }
            let before = pc.listed();
            for file in ["k.deb", "k.tar.xz"] {
                std::fs::write(pc.at("served").join(file), "another file").unwrap();
            }
            stopped(&pc, &pc.run(&[]), 21, "not the one we published", &before);
        }
        let before = pc.listed();
        pc.stand_in(tool, cut);
        stopped(
            &pc,
            &pc.run(&[]),
            20,
            "The download did not finish",
            &before,
        );
        assert!(!pc.log().contains("apt-get"));
        assert!(std::fs::read_dir(pc.at("tmp")).unwrap().next().is_none());
    }
}

/// Each step that can fail once the file is there; `mv` fails at the last one, with the old copy already aside. The menu
/// comes after the new copy has its place, which then stays.
#[test]
fn a_step_that_fails_leaves_the_old_copy_or_nothing() {
    let fails = |tool: &str| match tool {
        "mv" => LAST_MV,
        "cp" => "#!/bin/sh\ncase $1 in\n-a*) exit 1 ;;\nesac\nexec /usr/bin/cp \"$@\"\n",
        _ => "#!/bin/sh\nexit 1\n",
    };
    for tool in ["tar", "mv"] {
        let pc = Pc::new("home");
        pc.stand_in(tool, fails(tool));
        stopped(
            &pc,
            &pc.run(&[]),
            1,
            "This did not finish.",
            &BTreeSet::new(),
        );
    }
    for tool in ["tar", "mv", "cp"] {
        let pc = Pc::new("home");
        assert_eq!(pc.run(&[]).code, 0);
        let mark = pc.write(".local/opt/keyxtend/old", "the old copy");
        let before = pc.listed();
        pc.stand_in(tool, fails(tool));
        stopped(&pc, &pc.run(&[]), 1, "This did not finish.", &before);
        assert_eq!(std::fs::read_to_string(mark).unwrap(), "the old copy");
        pc.stand_in("touch", fails("touch"));
        pc.stand_in(tool, &format!("#!/bin/sh\nexec /usr/bin/{tool} \"$@\"\n"));
        let done = pc.run(&[]);
        assert!(
            done.code == 1
                && done
                    .said
                    .ends_with("did not finish. Run the same command again.\n")
        );
        assert!(pc.root().join("bin/keyxtend").exists() && !pc.root().join("old").exists());
    }
}

/// Without hard links, where the first try leaves the folders, the old files are copied: the old copy still comes back
/// whole, and a running one shows by its own path, by which a new start knows a stuck one.
#[test]
fn a_disk_without_hard_links_updates_too() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let before = pc.listed();
    pc.write(".local/opt/keyxtend/old", "");
    pc.stand_in(
        "cp",
        "#!/bin/sh\nif [ \"$1\" = -al ]; then /usr/bin/mkdir \"$3\"; exit 1; fi\nexec /usr/bin/cp \"$@\"\n",
    );
    let old = pc.listed();
    pc.stand_in("mv", LAST_MV);
    stopped(&pc, &pc.run(&[]), 1, "This did not finish.", &old);
    pc.stand_in("mv", "#!/bin/sh\nexec /usr/bin/mv \"$@\"\n");
    let mut copy = pc.start();
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert_eq!(pc.listed(), before);
    let gone = format!("{}/bin/keyxtend (deleted)", pc.root().display());
    assert!(copy.runs());
    assert_eq!(copy.program(), gone);
}

/// Whatever part of the script arrives, up to any line and to any letter of the last command, it does nothing before that
/// is whole.
#[test]
fn half_a_script_does_nothing() {
    let pc = Pc::with_apt();
    let last = pc.script.rfind("\nmain ").unwrap() + 1;
    let whole = last + pc.script[last..].find('\n').unwrap();
    let lines = pc.script[..last].match_indices('\n').map(|(n, _)| n);
    for end in lines.chain(last..whole) {
        pc.pipe(&pc.script[..end], &["--folder"]);
        assert!(pc.log().is_empty() && pc.listed().is_empty(), "up to {end}");
    }
}
