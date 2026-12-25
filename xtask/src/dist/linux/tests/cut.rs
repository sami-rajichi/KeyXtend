//! A download that ends early: it goes on where it stopped, a few times, and parts that do not fit are thrown away.

use super::pc::{Done, Pc};
use super::*;

/// Stands in for curl or wget as the real ones do: after what is there with `CONTINUE` among its words, else from the
/// start. The first `$CUTS` calls bring 100 bytes only, and end with `CODE`. With `$ANEW` the server knows no parts and
/// sends the file from its start each time: curl refuses with 33, the wget of now leaves out what is there, and the new
/// one puts it all after that. Each call notes the bytes it found.
const LINE: &str = r#"#!/bin/sh
case " $* " in *' REFUSED '*) exit 2 ;; *' --version '*) exit 0 ;; esac
for word; do out=$last last=$word; done
out=${out#--output-document=} file=$SERVED/${last##*/}
case " $* " in *' CONTINUE '*) ;; *) /usr/bin/rm -f "$out" ;; esac
has=$(/usr/bin/stat -c %s "$out" 2>/dev/null) || has=0
echo "from $has" >>"$LOG"
skip=$has
if [ -n "${ANEW:-}" ] && [ "$has" -gt 0 ]; then
    case "$0 CODE" in */curl*) exit 33 ;; *' 0') skip=0 ;; esac
fi
if [ "$(grep -c from "$LOG")" -le "$CUTS" ]; then
    /usr/bin/tail -c "+$((skip + 1))" "$file" | head -c 100 >>"$out"
    exit CODE
fi
/usr/bin/tail -c "+$((skip + 1))" "$file" >>"$out"
"#;
/// Curl, the wget of now, and the new one, which ends well with half a file too: each one's name, its word for going on,
/// how it ends when it is cut, and the word it does not know.
const PROGRAMS: [[&str; 4]; 3] = [
    ["curl", "--continue-at -", "18", "none"],
    ["wget", "--continue", "4", "--force-progress"],
    ["wget", "--continue", "0", "--show-progress"],
];

/// A PC without apt whose download `program` is cut `cuts` times.
fn on([name, go_on, code, refused]: [&str; 4], cuts: u32) -> Pc {
    let mut pc = Pc::new("home");
    pc.without("curl");
    let line = LINE.replace("CONTINUE", go_on).replace("CODE", code);
    pc.stand_in(name, &line.replace("REFUSED", refused));
    pc.set("CUTS", &cuts.to_string());
    pc
}

/// What the calls of `pc` found, and the times it waited.
fn noted(pc: &Pc) -> (Vec<String>, usize) {
    let log = pc.log();
    let wait = format!("sleep {}", shipped().linux.install.pause_s);
    let waits = log.lines().filter(|l| *l == wait).count();
    let found = log.lines().filter_map(|l| l.strip_prefix("from "));
    (found.map(str::to_owned).collect(), waits)
}

fn retries(done: &Done) -> usize {
    let words = "The download stopped. Trying again...\n";
    done.said.matches(words).count()
}

#[test]
fn a_cut_download_goes_on_where_it_stopped() {
    for program in PROGRAMS {
        let pc = on(program, 2);
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{program:?}: {}", done.said);
        assert!(pc.root().join("bin/keyxtend").exists());
        let found = ["0", "100", "200"].map(str::to_owned).to_vec();
        assert_eq!(noted(&pc), (found, 2), "{program:?}");
        assert_eq!(retries(&done), 2, "{}", done.said);
    }
}

#[test]
fn after_the_last_try_the_same_words_come_and_nothing_half_stays() {
    let tries = usize::try_from(shipped().linux.install.tries).unwrap();
    for program in PROGRAMS {
        let pc = on(program, 99);
        let done = pc.run(&[]);
        assert_eq!(done.code, 20, "{program:?}: {}", done.said);
        let words = "The download did not finish. Check the internet connection, then run the same command again.\n";
        assert!(done.said.ends_with(words), "{}", done.said);
        assert_eq!(retries(&done), tries - 1, "{}", done.said);
        let (found, waits) = noted(&pc);
        assert_eq!((found.len(), waits), (tries, tries - 1));
        assert_eq!(pc.listed(), BTreeSet::new());
        assert!(std::fs::read_dir(pc.at("tmp")).unwrap().next().is_none());
    }
}

/// Behind a server that knows no parts curl says so, and the next try is whole. With the new wget the file holds its
/// start twice: only its fingerprint tells, and it comes once more.
#[test]
fn parts_that_do_not_fit_are_thrown_away_and_the_file_comes_whole_once() {
    for program in PROGRAMS {
        let mut pc = on(program, 1);
        pc.set("ANEW", "yes");
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{program:?}: {}", done.said);
        let found = |all: &[&str]| all.iter().copied().map(str::to_owned).collect::<Vec<_>>();
        let whole = match program[2] {
            "18" => (found(&["0", "100", "0"]), 2),
            "4" => (found(&["0", "100"]), 1),
            _ => (found(&["0", "100", "0"]), 1),
        };
        assert_eq!(noted(&pc), whole, "{program:?}");
        let pc = on(program, 1);
        pc.swap();
        let done = pc.run(&[]);
        assert_eq!(done.code, 21, "{program:?}: {}", done.said);
        assert_eq!(noted(&pc), (found(&["0", "100", "0"]), 1), "{program:?}");
        assert_eq!(pc.listed(), BTreeSet::new());
    }
}
