//! Another run may clear a run's name in the work folder at any moment, and then the folder may be a third one's.

use super::pc::Pc;
use super::turns::TAKEN;
use super::*;

/// The work folder.
const LOCK: &str = ".local/opt/.keyxtend";
/// The part that lets one run work at a time.
const TURN: &str = include_str!("../../../../../packaging/linux/turn.sh");
/// The end of a stopped run whose name another one clears while it looks for others. `$1` is the work folder, `$2` the
/// program's.
const CLEARED: &str = r#"
APP=keyxtend ROOT=.local/opt/keyxtend temp=/none root=$2 lock=$1
me=run.1-1 mine=$lock/$me work='' told=yes right=''
others() { rm -f "$mine"; return 1; }
leave
"#;

/// `then` done to the name, which is `$name`, each time a run puts its own in the place of an ended one's.
fn taken(pc: &Pc, then: &str) {
    pc.write(&format!("{LOCK}/run.1-1"), "");
    let then = format!("for name; do :; done; {then}");
    pc.stand_in("mv", &TAKEN.replace("THEN", &then));
}

#[test]
fn a_run_that_lost_its_name_tries_again() {
    let pc = Pc::new("home");
    taken(&pc, "/usr/bin/rm \"$name\"");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(!pc.home.join(LOCK).exists());
}

/// It lost the name twice, with the folder or without: nothing is closed to it, so it only asks to run it again.
#[test]
fn a_run_that_lost_it_twice_blames_no_folder_and_does_nothing() {
    let back = "/usr/bin/mv \"$name\" \"${name%/*}/run.1-1\"";
    let gone = "/usr/bin/rm -r \"${name%/*}\"";
    for args in [&[][..], &["--remove"]] {
        for then in [back, gone] {
            let pc = Pc::new("home");
            assert_eq!(pc.run(&[]).code, 0);
            taken(&pc, then);
            if then == gone {
                // The folder this run then makes itself goes too.
                let own = "#!/bin/sh\n/usr/bin/mv \"$@\" || exit\nfor name; do :; done\n\
                           case $name in */.keyxtend) /usr/bin/rm -r \"$name\" ;; */run.*) /usr/bin/rm -r \"${name%/*}\" ;; esac\n";
                pc.stand_in("mv", own);
            }
            let before = std::fs::read_dir(pc.root()).unwrap().count();
            let done = pc.run(args);
            let words = "This did not finish. Run the same command again.\n";
            assert_eq!((done.code, &*done.said), (1, words), "{then}");
            assert_eq!(std::fs::read_dir(pc.root()).unwrap().count(), before);
        }
    }
}

/// Without its name the folder may be a third run's by now, whose files stay as they are.
#[test]
fn a_stopped_run_whose_name_was_cleared_takes_no_folder() {
    let pc = Pc::new("home");
    for file in ["old/bin/keyxtend", "keyxtend/bin/keyxtend", "run.1-1"] {
        pc.write(&format!("{LOCK}/{file}"), file);
    }
    let mut whole = pc.listed();
    let mut shell = pc.shell();
    shell.args(["-c", &format!("{TURN}{CLEARED}"), "sh"]);
    shell.arg(pc.home.join(LOCK)).arg(pc.root());
    let done = pc::done(shell.spawn().unwrap());
    assert_eq!(done.code, 0, "{}", done.said);
    whole.remove(&format!("{LOCK}/run.1-1"));
    assert_eq!(pc.listed(), whole);
}
