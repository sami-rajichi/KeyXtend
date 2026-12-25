//! A throwaway PC on which one call of one program goes wrong, and which goes back to its first state for the next one.

use std::collections::BTreeMap;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

use super::copy::Running;
use super::pc::{Done, Pc, done};
use super::*;

/// How a call goes wrong: it does nothing and fails, it does its work and still fails, or the whole run gets the signal
/// of Ctrl+C's kind or the one nothing survives, before the call or with half its files done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum How {
    Fails,
    Late,
    Stopped,
    Killed,
    Torn,
}

/// Stands before the tool NAME at REAL, counts its calls, and lets the one `$BREAK` names go wrong as `$HOW` says. What
/// the script asks of other people's processes does not count.
const STEP: &str = r#"#!/bin/sh
case "NAME ${1:-}" in
'readlink /proc/'*) case $(/usr/bin/readlink "$1") in "$HOME"/*) ;; *) exit 1 ;; esac ;;
esac
echo >>"$CALLS/NAME"
n=0
while read -r _; do n=$((n + 1)); done <"$CALLS/NAME"
if [ "NAME $n" = "$BREAK" ]; then
    case $HOW in
    Fails) exit 2 ;;
    Late) 'REAL' "$@"; exit 2 ;;
    Stopped) kill -TERM 0 ;;
    Killed) kill -KILL 0 ;;
    Torn)
        [ NAME = rm ] || 'REAL' "$@"
        for last; do :; done
        [ NAME != tar ] || last=.
        /usr/bin/find "$last" -type f | /usr/bin/sed -n 'p;n' | while IFS= read -r file; do
            /usr/bin/rm -f "$file"
        done
        kill -KILL 0
        ;;
    esac
fi
exec 'REAL' "$@"
"#;

/// Every file of a folder by its place, with what is in it, or where a link leads, the same on every PC. An empty folder is
/// nothing.
pub(super) type Tree = BTreeMap<String, String>;

/// The PC, and what it was before the first call went wrong.
pub(super) struct Broken {
    pub pc: Pc,
    /// Runs in the removal's place: a copy that must end.
    pub copy: Option<Running>,
    starts: bool,
}

impl Broken {
    /// Puts a counter before each program of `pc`, and keeps its state; with `starts` each run finds a running copy.
    pub fn new(pc: Pc, starts: bool) -> Self {
        for folder in ["real", "calls", "first"] {
            std::fs::create_dir(pc.at(folder)).unwrap();
        }
        for tool in std::fs::read_dir(pc.at("bin")).unwrap() {
            let (from, name) = tool.map(|t| (t.path(), t.file_name())).unwrap();
            let real = pc.at("real").join(&name);
            std::fs::rename(from, &real).unwrap();
            let text = STEP.replace("NAME", name.to_str().unwrap());
            pc.stand_in(
                name.to_str().unwrap(),
                &text.replace("REAL", real.to_str().unwrap()),
            );
        }
        let own = Self {
            pc,
            copy: None,
            starts,
        };
        own.copies("", "first/");
        own
    }

    /// Copies the PC's changing parts from one place to another.
    fn copies(&self, from: &str, to: &str) {
        for part in ["home", "state", "rule"] {
            let (from, to) = [from, to].map(|p| self.pc.at(&format!("{p}{part}"))).into();
            let _ = std::fs::remove_dir_all(&to);
            let _ = std::fs::remove_file(&to);
            if from.exists() {
                let made = Command::new("/usr/bin/cp")
                    .arg("-a")
                    .args([from, to])
                    .status();
                assert!(made.unwrap().success());
            }
        }
    }

    /// The first state again, with a new copy running where one ran.
    pub fn restore(&mut self) {
        self.copy = None;
        self.copies("first/", "");
        let _ = std::fs::remove_file(self.pc.at("pass"));
        for folder in ["tmp", "calls"] {
            let _ = std::fs::remove_dir_all(self.pc.at(folder));
            std::fs::create_dir(self.pc.at(folder)).unwrap();
        }
        self.copy = self.starts.then(|| self.pc.start());
    }

    /// Runs the script with `args`, while the call `step` of a program goes wrong as `how`.
    pub fn run(&self, args: &[&str], step: &str, how: How) -> Done {
        let file = self.pc.at("script.sh");
        std::fs::write(&file, &self.pc.script).unwrap();
        // A signal the test's own start ignores would reach no trap.
        let mut shell = Command::new("/usr/bin/env");
        shell
            .args(["--default-signal", "/bin/sh"])
            .arg(file)
            .args(args)
            .current_dir("/")
            .env_clear()
            .env("HOME", &self.pc.home)
            .env("PATH", self.pc.at("bin"))
            .env("CALLS", self.pc.at("calls"))
            .env("BREAK", step)
            .env("HOW", format!("{how:?}"))
            .envs(self.pc.vars.iter().map(|(n, v)| (n, v)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        done(shell.spawn().unwrap())
    }

    /// Runs the script with `args` and nothing going wrong.
    pub fn clean(&self, args: &[&str]) -> Done {
        self.run(args, "", How::Fails)
    }

    /// Each call the last run made, as `<program> <which>`.
    pub fn steps(&self) -> Vec<String> {
        let mut steps = Vec::new();
        for tool in std::fs::read_dir(self.pc.at("calls")).unwrap() {
            let tool = tool.unwrap();
            let calls = std::fs::read_to_string(tool.path())
                .unwrap()
                .lines()
                .count();
            let name = tool.file_name().into_string().unwrap();
            steps.extend((1..=calls).map(|n| format!("{name} {n}")));
        }
        steps.sort();
        steps
    }

    /// Everything of the home, and whether the package is in.
    pub fn state(&self) -> (Tree, bool) {
        (self.tree(&self.pc.home), self.pc.at("state").exists())
    }

    /// The folders of a run that hold a file, beside the program's or in the temporary folder.
    pub fn hidden(&self) -> Vec<PathBuf> {
        let within = |dir: PathBuf| std::fs::read_dir(dir).into_iter().flatten();
        let ours = |e: &PathBuf| !e.ends_with("keyxtend") && !self.tree(e).is_empty();
        let opt = within(self.pc.home.join(".local/opt")).chain(within(self.pc.at("tmp")));
        opt.map(|e| e.unwrap().path()).filter(ours).collect()
    }

    /// Everything under `root`; nothing where it is not there.
    pub fn tree(&self, root: &Path) -> Tree {
        let mut all = Tree::new();
        let mut todo = vec![root.to_path_buf()];
        while let Some(folder) = todo.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten() {
                let path = entry.unwrap().path();
                let kind = path.symlink_metadata().unwrap().file_type();
                if kind.is_dir() {
                    todo.push(path);
                    continue;
                }
                let what = if kind.is_symlink() {
                    std::fs::read_link(&path)
                        .unwrap()
                        .into_os_string()
                        .into_encoded_bytes()
                } else {
                    std::fs::read(&path).unwrap()
                };
                let what =
                    String::from_utf8_lossy(&what).replace(self.pc.at("").to_str().unwrap(), "");
                let place = path.strip_prefix(root).unwrap().to_str().unwrap();
                all.insert(place.to_owned(), what);
            }
        }
        all
    }
}
