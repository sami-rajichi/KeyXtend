//! One run works at a time, and only what an ended one left is cleared or taken over.

use std::process::Stdio;
use std::sync::Mutex;

use super::pc::{Pc, done};
use super::*;

/// Runs the same command once more while the first one downloads, then brings the file as before.
const SECOND: &str = r#"#!/bin/sh
if [ ! -e "$SAID" ]; then
    echo first >"$SAID"
    for word in '' --remove; do
        /bin/sh "$SCRIPT" $word >>"$SAID" 2>&1
        echo "code $?" >>"$SAID"
    done
fi
"#;

/// Tells in the log when another run downloads too.
const APART: &str = "#!/bin/sh\n/usr/bin/mkdir \"$LOG.in\" || echo two >>\"$LOG\"\n";
/// Takes the lock a killed run left as asked, then lets another run do `THEN` to it.
pub(super) const TAKEN: &str =
    "#!/bin/sh\n/usr/bin/mv \"$@\" || exit\ncase $* in\n*'/run.1-1 '*) THEN ;;\nesac\n";
/// How many rounds with two runs each of the threads makes.
const ROUNDS: usize = 24;

/// The run a process of this PC would have the lock as: its number and the start the kernel tells.
fn run_of(process: u32) -> String {
    let stat = std::fs::read_to_string(format!("/proc/{process}/stat")).unwrap();
    let (_, facts) = stat.rsplit_once(')').unwrap();
    let began = facts.split_whitespace().nth(19).unwrap();
    format!("run.{process}-{began}")
}

/// Starts two runs at once on `pc`, where a killed one left its lock with `names` in it, and tells how many of them did
/// their work, or what went wrong.
fn pair(pc: &Pc, names: &[&str], clean: &BTreeSet<String>) -> Result<usize, String> {
    let lock = pc.home.join(".local/opt/.keyxtend");
    std::fs::create_dir_all(&lock).unwrap();
    for name in names {
        std::fs::write(lock.join(name), "").unwrap();
    }
    let both = [(); 2].map(|()| {
        let mut shell = pc.shell();
        shell.arg(pc.at("script.sh")).stdin(Stdio::null());
        shell.spawn().unwrap()
    });
    let ends = both.map(done);
    let worked = ends.iter().filter(|d| d.code == 0).count();
    let good = ends.iter().all(|d| [0, 24].contains(&d.code));
    // Where both gave way to each other the folder waits for the next run.
    let left = worked == 0 && std::fs::remove_dir(lock).is_ok() || pc.listed() == *clean;
    if good && left && pc.root().join("bin/keyxtend").exists() && !pc.log().contains("two") {
        return Ok(worked);
    }
    Err(format!("{names:?}: {ends:?}, {}", pc.log()))
}

/// Two runs that start together on what a killed one left: one works at most, and a whole copy stands.
#[test]
fn two_runs_at_once_never_share_the_folder() {
    let (faults, worked) = (Mutex::new(Vec::new()), Mutex::new([[0; 3]; 3]));
    let rounds = || {
        let pc = Pc::new("home");
        let curl = std::fs::read_to_string(pc.at("bin/curl")).unwrap();
        let (_, bring) = curl.split_once('\n').unwrap();
        let alone = format!("{APART}{bring}/usr/bin/rmdir \"$LOG.in\"\n");
        pc.stand_in("curl", &alone);
        std::fs::write(pc.at("script.sh"), &pc.script).unwrap();
        assert_eq!(pc.run(&[]).code, 0);
        let clean = pc.listed();
        for round in 0..ROUNDS {
            let names = [&["run.1-1"][..], &[], &["run.1-1", "run.1-2"]][round % 3];
            match pair(&pc, names, &clean) {
                Ok(runs) => worked.lock().unwrap()[round % 3][runs] += 1,
                // The next round would need a whole copy again.
                Err(fault) => return faults.lock().unwrap().push(fault),
            }
        }
    };
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, usize::from) {
            s.spawn(rounds);
        }
    });
    let (faults, worked) = (faults.into_inner().unwrap(), worked.into_inner().unwrap());
    println!("by name, none, two names: rounds in which no run, one and both worked: {worked:?}");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A run that finds another one in the folder after it put its own name there takes only that name away, also when it is
/// stopped at that moment.
#[test]
fn a_run_that_came_second_leaves_the_others_folder_as_it_is() {
    let other = format!(".local/opt/.keyxtend/{}", run_of(std::process::id()));
    for (then, code) in [("", 24), ("; kill -TERM \"$PPID\"", 1)] {
        let mut pc = Pc::new("home");
        for place in ["old/bin/keyxtend", "keyxtend/bin/keyxtend"] {
            pc.write(&format!(".local/opt/.keyxtend/{place}"), place);
        }
        let lock = pc.write(&other, "");
        let whole = pc.listed();
        std::fs::rename(&lock, lock.with_file_name("run.1-1")).unwrap();
        pc.set("OTHER", lock.to_str().unwrap());
        pc.stand_in(
            "mv",
            &TAKEN.replace("THEN", &format!("echo >\"$OTHER\"{then}")),
        );
        let done = pc.run(&[]);
        assert_eq!(done.code, code, "{}", done.said);
        assert_eq!(pc.listed(), whole);
    }
}

/// Once its name is gone the folder may be another run's, and the second try to give it back clears nothing.
#[test]
fn a_run_that_gave_the_folder_back_clears_nothing_more() {
    let mut pc = Pc::new("home");
    let name = run_of(std::process::id());
    pc.set(
        "OTHER",
        pc.home.join(".local/opt/.keyxtend").to_str().unwrap(),
    );
    let text = format!(
        "#!/bin/sh\ncase $* in */.keyxtend) echo >\"$OTHER/{name}\"; echo >\"$OTHER/k\" ;; esac\nexec /usr/bin/rmdir \"$@\"\n"
    );
    pc.stand_in("rmdir", &text);
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    let lock = pc.home.join(".local/opt/.keyxtend");
    assert!(lock.join(name).exists() && lock.join("k").exists());
}

#[test]
fn a_second_run_waits_for_no_one_and_changes_nothing() {
    for mut pc in [Pc::new("home"), Pc::with_apt()] {
        let curl = std::fs::read_to_string(pc.at("bin/curl")).unwrap();
        let (_, bring) = curl.split_once('\n').unwrap();
        pc.stand_in("curl", &format!("{SECOND}{bring}"));
        std::fs::write(pc.at("script.sh"), &pc.script).unwrap();
        for (name, file) in [("SAID", "said"), ("SCRIPT", "script.sh")] {
            let file = pc.at(file).to_str().unwrap().to_owned();
            pc.set(name, &file);
        }
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{}", done.said);
        let busy = "This command is already running, perhaps in another window. Wait until it is done, then run it \
                    again.\ncode 24\n";
        let said = std::fs::read_to_string(pc.at("said")).unwrap();
        assert_eq!(said, format!("first\n{busy}{busy}"));
        assert!(pc.root().exists() || pc.at("state").exists());
        assert!(!pc.home.join(".local/opt/.keyxtend").exists());
    }
}

/// A number that another program has by now is no run's, and neither is a folder without a name in it.
#[test]
fn a_run_that_ended_gives_way() {
    let clean = {
        let pc = Pc::new("home");
        assert_eq!(pc.run(&[]).code, 0);
        pc.listed()
    };
    let me = std::process::id();
    for name in [format!("run.{me}-1"), "run.1-x".into(), "k.tar.xz".into()] {
        let pc = Pc::new("home");
        pc.write(&format!(".local/opt/.keyxtend/{name}"), "");
        pc.write(".local/opt/.keyxtend/half/bin/keyxtend", "half");
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{name}: {}", done.said);
        assert_eq!(pc.listed(), clean, "{name}");
    }
    let pc = Pc::new("home");
    std::fs::create_dir_all(pc.home.join(".local/opt/.keyxtend")).unwrap();
    assert_eq!(pc.run(&[]).code, 0, "a folder with nothing in it");
}

/// Makes what other people may have beside our folders at `start`: folders and files with near names, and a file and a link
/// with a run's.
fn near(start: &str) -> Vec<String> {
    let folders = [
        "notes-2026",
        "old-copy",
        "run.my-notes",
        "run.1-1-1",
        "run.-1",
        "run.1-",
        "run.11",
    ];
    let files = ["log-1", "2026-12-22.log", "run.1-1", "run.1-2.AbCdEf"];
    let at = |name: &&str| format!("{start}.{name}");
    for folder in folders.iter().map(at) {
        std::fs::create_dir_all(folder).unwrap();
    }
    for file in files.iter().map(at) {
        std::fs::write(file, "mine").unwrap();
    }
    std::os::unix::fs::symlink("/", at(&"run.1-3")).unwrap();
    let all = folders.iter().chain(&files).chain(&["run.1-3"]);
    all.map(at).collect()
}

#[test]
fn only_what_an_ended_run_left_is_cleared() {
    let pc = Pc::with_apt();
    let live = run_of(std::process::id());
    let dead = format!("run.{}-1", std::process::id());
    let place = |run: &str| {
        let folder = pc.home.join(format!(".local/opt/.keyxtend.{run}"));
        [folder, pc.at(&format!("tmp/keyxtend.{run}.AbCdEf"))]
    };
    for folder in [place(&live), place(&dead)].iter().flatten() {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join("k.tar.xz"), "half").unwrap();
    }
    let others: Vec<String> = [pc.at("tmp/keyxtend"), pc.home.join(".local/opt/.keyxtend")]
        .iter()
        .flat_map(|p| near(p.to_str().unwrap()))
        .collect();
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    for file in &others {
        assert!(Path::new(file).symlink_metadata().is_ok(), "{file}");
    }
    assert!(place(&live).iter().all(|f| f.exists()));
    assert!(!place(&dead).iter().any(|f| f.exists()));
}

/// After a power cut in the swap the only script on a PC without a network is the stranded copy's own.
#[test]
fn the_stranded_copy_puts_itself_back() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let clean = pc.listed();
    pc.without("curl");
    let work = pc.home.join(".local/opt/.keyxtend");
    for (args, code) in [(&[][..], 3), (&["--remove"], 0)] {
        pc.write(".local/opt/.keyxtend/keyxtend/bin/keyxtend", "new");
        pc.write(".local/opt/.keyxtend/run.1-1", "");
        std::fs::rename(pc.root(), work.join("old")).unwrap();
        let done = pc.kept(&work.join("old"), args);
        assert_eq!(done.code, code, "{}", done.said);
        let left = if code == 0 {
            BTreeSet::new()
        } else {
            clean.clone()
        };
        assert_eq!(pc.listed(), left);
    }
}
