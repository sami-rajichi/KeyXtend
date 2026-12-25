//! Every call of every program may go wrong, at an install, an update, a change to the package and a removal. A whole
//! copy must then stand or come back by the script alone, and what the script says must be true.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::broken::{Broken, How, Tree};
use super::copy::Running;
use super::pc::{Done, Pc};
use super::*;

/// The sentence of a run that did not finish, which promises that the next one will, and the one on the mouse rule's file.
const FAILED: &str = "This did not finish. Run the same command again.\n";
const RULE: &str = "One file of the mouse help is left";
/// An icon that only the old version has.
const OLD_ICON: &str = "icons/hicolor/8x8/apps/keyxtend.png";

/// What a person does, and on which PC.
struct Scene {
    name: &'static str,
    pc: fn() -> Pc,
    args: &'static [&'static str],
    /// The other thing they may do after a run that was killed.
    other: &'static [&'static str],
}

const SCENES: [Scene; 6] = [
    Scene {
        name: "install",
        pc: || Pc::new("home"),
        args: &[],
        other: &["--remove"],
    },
    Scene {
        name: "wget",
        pc: || {
            let pc = Pc::new("home");
            pc.with_wget("--force-progress");
            pc
        },
        args: &[],
        other: &["--remove"],
    },
    Scene {
        name: "update",
        pc: || with_old(Pc::new("home")),
        args: &[],
        other: &["--remove"],
    },
    Scene {
        name: "change",
        pc: || with_old(Pc::with_apt()),
        args: &[],
        other: &["--remove"],
    },
    Scene {
        name: "removal",
        pc: || {
            let pc = with_old(Pc::with_apt());
            std::fs::write(pc.at("rule"), "").unwrap();
            pc
        },
        args: &["--remove"],
        other: &[],
    },
    Scene {
        name: "package",
        pc: || {
            let pc = Pc::with_apt();
            assert_eq!(pc.run(&[]).code, 0);
            pc
        },
        args: &["--remove"],
        other: &[],
    },
];

/// `pc` with an older copy in the person's folder, its start at sign-in, and their data.
fn with_old(pc: Pc) -> Pc {
    assert_eq!(pc.run(&["--folder"]).code, 0);
    pc.write(".local/opt/keyxtend/bin/keyxtend-worker", "old");
    pc.write(&format!(".local/opt/keyxtend/share/{OLD_ICON}"), "old");
    pc.write(&format!(".local/share/{OLD_ICON}"), "old");
    pc.write(".local/share/KeyXtend/settings.toml", "mine");
    let program = pc.root().join("bin/keyxtend");
    let start = format!("[Desktop Entry]\nTryExec={}\n", program.display());
    pc.write(".config/autostart/keyxtend.desktop", &start);
    pc
}

/// What a run may leave: the ends of a whole one, and the copies that count as whole. `before` is what it found.
struct Ends {
    before: Tree,
    good: Vec<(Tree, bool)>,
    other: Vec<(Tree, bool)>,
    copies: Vec<Tree>,
    first: bool,
}

impl Ends {
    /// Learns them from runs in which nothing goes wrong, or only the administrator refuses.
    fn of(on: &mut Broken, scene: &Scene) -> (Self, Vec<String>) {
        let mut end = |args: &[&str], refused: bool| {
            on.restore();
            let done = if refused {
                // The first call only tells whether the second will ask.
                on.run(args, "sudo 2", How::Fails)
            } else {
                on.clean(args)
            };
            [0, 18].contains(&done.code).then(|| on.state())
        };
        let mut ends = |args: &[&str]| -> Vec<(Tree, bool)> {
            let whole = end(args, false).expect(scene.name);
            [Some(whole), end(args, true)]
                .into_iter()
                .flatten()
                .collect()
        };
        let (good, other) = (ends(scene.args), ends(scene.other));
        on.restore();
        let before = on.state().0;
        let old = on.tree(&on.pc.root());
        let first = old.is_empty();
        on.clean(&["--folder"]);
        let copies = vec![old, on.tree(&on.pc.root())];
        on.restore();
        on.clean(scene.args);
        let ends = Self {
            before,
            good,
            other,
            copies: copies.into_iter().filter(|c| !c.is_empty()).collect(),
            first,
        };
        (ends, on.steps())
    }

    /// True when a whole copy stands, or a hidden one waits that the script puts back.
    fn keyboard(&self, on: &Broken) -> bool {
        let waits = on.hidden().into_iter().map(|h| h.join("old"));
        let whole = |dir: PathBuf| self.copies.contains(&on.tree(&dir));
        on.state().1 || whole(on.pc.root()) || waits.into_iter().any(whole)
    }

    /// True when the old copy stands, but no longer with the menu it had.
    fn mixed(&self, on: &Broken) -> bool {
        let (now, package) = on.state();
        let hidden = |place: &String| place.starts_with(".local/opt/.");
        let now: Tree = now.into_iter().filter(|(p, _)| !hidden(p)).collect();
        !package && !self.first && on.tree(&on.pc.root()) == self.copies[0] && now != self.before
    }

    /// Why `done` is no end the script may leave and tell, if it is none.
    fn fault(&self, on: &mut Broken, scene: &Scene, step: &str, done: &Done) -> Option<String> {
        let removal = scene.args == ["--remove"];
        let gone = self.first && on.tree(&on.pc.home).is_empty();
        if done.code != 0 && !removal && !gone && !self.keyboard(on) {
            return Some("no whole copy".into());
        }
        if !removal && self.mixed(on) {
            return Some("the old copy with another menu".into());
        }
        if !on.hidden().is_empty() {
            return Some(format!("left {:?}", on.hidden()));
        }
        match done.code {
            0 if !self.good.contains(&on.state()) => {
                return Some(format!("not the end it tells: {}", done.said));
            }
            0 if removal && on.copy.as_mut().is_some_and(|c| !c.ended()) => {
                return Some("the copy goes on".into());
            }
            0 if removal && on.pc.at("rule").exists() != done.said.contains(RULE) => {
                return Some("the mouse rule's file is not as it tells".into());
            }
            0 => return None,
            1 if done.said.ends_with(FAILED) => {}
            // A C library that does not tell its version is another one.
            11 if step.starts_with("getconf") => {}
            22 if on.state().1 => {}
            _ => {
                return Some(format!(
                    "code {} is not the reason: {}",
                    done.code, done.said
                ));
            }
        }
        next(on, scene.args, &self.good, removal)
    }
}

/// Why the next run, with `args`, does not bring the PC to one of `ends`; with `none` it may find nothing to remove.
fn next(on: &mut Broken, args: &[&str], ends: &[(Tree, bool)], none: bool) -> Option<String> {
    let done = on.clean(args);
    let good = done.code == 0 || (done.code == 18 && none);
    let ended = args != ["--remove"] || on.copy.as_mut().is_none_or(Running::ended);
    let good = good && ended && ends.contains(&on.state()) && on.hidden().is_empty();
    (!good).then(|| format!("then {args:?}: code {} {}", done.code, done.said))
}

/// Lets the call `step` go wrong in each way, and says each fault.
fn tried(on: &mut Broken, scene: &Scene, ends: &Ends, step: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let mut fault = |how: How, why: Option<String>| {
        faults.extend(why.map(|w| format!("{}, {step}, {how:?}: {w}", scene.name)));
    };
    for how in [How::Fails, How::Late, How::Stopped] {
        on.restore();
        let done = on.run(scene.args, step, how);
        fault(how, ends.fault(on, scene, step, &done));
    }
    let removal = scene.args == ["--remove"];
    let torn = ["rm ", "cp ", "tar "].iter().any(|t| step.starts_with(t));
    for how in [How::Killed, How::Torn]
        .into_iter()
        .take(1 + usize::from(torn))
    {
        for (args, good) in [(scene.args, &ends.good), (scene.other, &ends.other)] {
            on.restore();
            on.run(scene.args, step, how);
            let none = !removal && !ends.first && !ends.keyboard(on);
            fault(how, none.then(|| "no whole copy".into()));
            let mixed = !removal && ends.mixed(on);
            fault(how, mixed.then(|| "the old copy with another menu".into()));
            fault(how, next(on, args, good, ends.first || removal));
        }
    }
    faults
}

#[test]
fn whatever_goes_wrong_a_whole_copy_stands_and_the_words_are_true() {
    let faults = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    for scene in &SCENES {
        let pc = || Broken::new((scene.pc)(), scene.name == "removal");
        let (ends, steps) = Ends::of(&mut pc(), scene);
        println!("{}: {} calls", scene.name, steps.len());
        let next = AtomicUsize::new(0);
        let work = || {
            let mut on = pc();
            while let Some(step) = steps.get(next.fetch_add(1, Ordering::Relaxed)) {
                let found = tried(&mut on, scene, &ends, step);
                faults.lock().unwrap().extend(found);
            }
        };
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(work);
            }
        });
    }
    let faults = faults.into_inner().unwrap();
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}
