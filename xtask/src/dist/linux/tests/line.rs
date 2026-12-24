//! The website's own line, run as a person pastes it, by each program that may bring the script.

use std::process::{Command, Stdio};

use super::pc::{Done, Pc, done};
use super::*;

/// What `$ANSWER` comes back for the address: by curl, which follows no redirect without a word for it and brings the
/// page about it, then by wget. The new wget ends well also with half a file, and with nothing for a refused redirect.
const CURL: &str = r#"#!/bin/sh
echo "curl $*" >>"$LOG"
case "$ANSWER $*" in
online*)
    for word; do out=$last last=$word; done
    [ -d "${out%/*}" ] || out=/dev/stdout
    /usr/bin/cat "$SERVED/${last##*/}" >"$out"
    ;;
offline*) exit 6 ;;
missing*' -fsm '*) exit 22 ;;
cut*) /usr/bin/head -c 9000 "$SERVED/install.sh"; exit 18 ;;
*' -L'*) echo followed ;;
*) echo '<html>' ;;
esac
"#;
const WGET: &str = r#"#!/bin/sh
echo "wget $*" >>"$LOG"
case "$ANSWER $*" in
online*) /usr/bin/cat "$SERVED/install.sh" ;;
offline*) exit 4 ;;
missing*) exit 8 ;;
cut*) /usr/bin/head -c 9000 "$SERVED/install.sh"; exit CUT ;;
*' --max-redirect=0 '*) exit MOVED ;;
*) echo followed ;;
esac
"#;

/// Each language's line, for a script at a made-up address.
fn lines() -> Vec<(String, String)> {
    let made = with(|p| script::lines(p, "https://example.org/install.sh")).unwrap();
    let parts = made.iter().map(|l| l.split_once(": ").unwrap());
    parts.map(|(l, c)| (l.to_owned(), c.to_owned())).collect()
}

/// Pastes `line` into the shell `shell` of the PC, with `words` typed after it.
fn paste(pc: &Pc, shell: &str, line: &str, words: &str) -> Done {
    let mut typed = Command::new(shell);
    typed
        .args(["-c", &format!("{line}{words}")])
        .current_dir("/")
        .env_clear()
        .env("HOME", &pc.home)
        .env("PATH", pc.at("bin"))
        .envs(pc.vars.iter().map(|(n, v)| (n, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    done(typed.spawn().unwrap())
}

#[test]
fn it_installs_and_takes_a_word_after_it() {
    let (_, line) = &lines()[0];
    for shell in ["/bin/sh", "/bin/bash"] {
        let mut pc = Pc::new("home");
        std::fs::write(pc.at("served/install.sh"), &pc.script).unwrap();
        pc.stand_in("curl", CURL);
        pc.set("ANSWER", "online");
        let done = paste(&pc, shell, line, "");
        assert_eq!(done.code, 0, "{}", done.said);
        assert!(pc.root().join("bin/keyxtend").exists());
        assert!(
            pc.log()
                .starts_with("curl --proto =https -fsm 30 https://example.org/install.sh\n"),
            "{}",
            pc.log()
        );
        let done = paste(&pc, shell, line, " --remove");
        assert_eq!(done.code, 0, "{}", done.said);
        assert_eq!(pc.listed(), BTreeSet::new());
    }
}

/// No answer, a page that is not there, one that moved, and half a script: each ends with one sentence, and nothing else.
#[test]
fn a_script_that_does_not_come_is_told_in_one_sentence() {
    let lines = lines();
    assert!(lines.iter().map(|(l, _)| l).eq(&shipped().languages));
    let wget = |cut: &str, moved: &str| WGET.replace("CUT", cut).replace("MOVED", moved);
    let programs = [CURL.to_owned(), wget("4", "8"), wget("0", "0")];
    for (n, program) in programs.iter().enumerate() {
        for answer in ["offline", "missing", "moved", "cut"] {
            for (lang, line) in &lines {
                let mut pc = Pc::new("home");
                pc.without("curl");
                std::fs::write(pc.at("served/install.sh"), &pc.script).unwrap();
                pc.set("ANSWER", answer);
                pc.stand_in(if n == 0 { "curl" } else { "wget" }, program);
                let done = paste(&pc, "/bin/sh", line, "");
                let want = said(lang);
                assert_eq!((done.code, done.said), (1, want), "{n} {answer}");
                assert_eq!(pc.log().lines().count(), 1, "{}", pc.log());
                assert_eq!(pc.listed(), BTreeSet::new());
            }
        }
    }
}

/// The sentence of `lang` with its line's end, as the texts have it.
fn said(lang: &str) -> String {
    let texts = crate::dist::fill::template(&root(), &shipped().linux.install.texts).unwrap();
    let texts: toml::Table = toml::from_str(&texts).unwrap();
    format!("{}\n", texts[lang]["line"].as_str().unwrap())
}
