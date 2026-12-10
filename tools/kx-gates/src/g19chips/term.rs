//! The gate's own terminals: Windows Terminal as `[apps.terminal]` starts it, and the classic console as
//! `[g19_product.console]` names it with no standard handles (`conhost`), each on a script of the gate's in its out
//! folder; closing one ends what it started and deletes its files.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::process::Child;

use windows::Win32::Foundation::HWND;

use crate::apps::{AppKind, Ctx, INPUT, Opened};
use crate::g19chips::conhost;
use crate::launch::launch;
use crate::proc::Process;
use crate::winfind::{self, Match};
use crate::{out, win};

/// Which terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Windows Terminal.
    Terminal,
    /// The classic console.
    Console,
}

impl Kind {
    /// Its name in the result line and in its files' names.
    pub fn name(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Console => "console",
        }
    }
}

/// The program the gate started for a terminal, which its close ends.
enum Prog {
    /// Windows Terminal's, as `launch` starts it.
    Child(Child),
    /// The classic console's conhost, started with no standard handles.
    Console(Process),
}

impl Prog {
    /// Ends the program if it still runs.
    fn end(&mut self) {
        let _ = match self {
            Self::Child(c) => c.kill().map_err(|e| e.to_string()),
            Self::Console(p) => p.end(),
        };
    }
}

/// A terminal the gate started: its window, its program, its script's files, and what its ready file says.
pub struct Term {
    /// Its window.
    pub hwnd: HWND,
    /// What the script wrote to mark itself ready.
    pub mark: String,
    child: Prog,
    files: [PathBuf; 3],
}

impl Term {
    /// The lines the script wrote to its out file so far.
    pub fn lines(&self) -> Vec<String> {
        let text = std::fs::read_to_string(&self.files[2]).unwrap_or_default();
        text.lines().map(String::from).collect()
    }

    /// The terminal as the gate's acts take an app: its window, nothing for the clean-up to close.
    pub fn app(&self) -> Opened {
        Opened {
            kind: AppKind::Terminal,
            hwnd: self.hwnd,
            child: None,
            file: None,
            title_has: None,
        }
    }
}

/// The script, ready and out files of terminal `kind` running script `tag`.
fn files(ctx: &Ctx, kind: Kind, tag: &str) -> [PathBuf; 3] {
    let named = |part: &str| ctx.file(&format!("-{}-{tag}{part}", kind.name()));
    [named(".ps1"), named("-ready.txt"), named("-out.txt")]
}

/// What starting a terminal gave: its window and program, or why no window showed, so its case did not run.
type Started = Result<(HWND, Prog), String>;

/// The classic console on `script`, and its window once it shows; else why none showed and how conhost ended.
fn console(ctx: &Ctx, script: &str) -> Result<Started, String> {
    let (c, wait) = (
        &ctx.cfg.g19_product.console,
        ctx.cfg.app(AppKind::Terminal.name())?.wait_ms,
    );
    let m = Match {
        class: Some(c.class.clone()),
        skip: win::snapshot(),
        ..Match::default()
    };
    let args: Vec<String> = c.args.iter().map(|a| a.replace(INPUT, script)).collect();
    let host = conhost::start(&c.exe, &args)?;
    let Some(hwnd) = winfind::wait_for(&m, wait, ctx.cfg.timing.poll_ms) else {
        let how = conhost::ended(host.exit_code());
        let _ = host.end();
        return Ok(Err(format!("no {} window after {wait} ms; {how}", c.class)));
    };
    Ok(Ok((hwnd, Prog::Console(host))))
}

/// Terminal `kind` on the script `text` writes for its ready and out files, which the gate names `tag`, once the
/// script marked itself ready; else why the console showed no window, its files gone, so the script ends too.
pub fn open(
    ctx: &Ctx,
    kind: Kind,
    tag: &str,
    text: impl FnOnce(&Path, &Path) -> String,
) -> Result<Result<Term, String>, String> {
    let wait = ctx.cfg.app(AppKind::Terminal.name())?.wait_ms;
    let files = files(ctx, kind, tag);
    out::write(&files[0], &text(&files[1], &files[2]))?;
    let script = files[0].to_string_lossy().into_owned();
    let started = match kind {
        Kind::Terminal => launch(ctx, AppKind::Terminal.name(), &script, None)
            .map(|(hwnd, child)| Ok((hwnd, Prog::Child(child)))),
        Kind::Console => console(ctx, &script),
    };
    let (hwnd, child) = match started {
        Ok(Ok(s)) => s,
        Ok(Err(why)) => {
            let why = format!("{why}; script ready: {}", files[1].exists());
            return unshown(why, &remove(&files));
        }
        Err(e) => return Err(format!("{e}; clean-up: {:?}", remove(&files))),
    };
    let mut term = Term {
        hwnd,
        mark: String::new(),
        child,
        files,
    };
    match out::wait_read(&term.files[1], wait, ctx.cfg.timing.poll_ms) {
        Ok(mark) => {
            term.mark = mark;
            Ok(Ok(term))
        }
        Err(e) => Err(format!(
            "{} not ready: {e}; clean-up: {:?}",
            kind.name(),
            close(ctx, term)
        )),
    }
}

/// A terminal that showed no window, for `why`: it did not run once its files are gone, else what `left` says fails.
fn unshown<T>(why: String, left: &[String]) -> Result<Result<T, String>, String> {
    if left.is_empty() {
        Ok(Err(why))
    } else {
        Err(format!("{why}; clean-up: {left:?}"))
    }
}

/// Closes `term`'s window, ends its program and deletes its files; what was left.
pub fn close(ctx: &Ctx, mut term: Term) -> Vec<String> {
    let t = &ctx.cfg.timing;
    let mut left = Vec::new();
    let _ = win::close(term.hwnd);
    if !winfind::wait_gone(term.hwnd, t.close_wait_ms, t.poll_ms) {
        left.push(format!("left open: {}", win::describe(term.hwnd)));
    }
    term.child.end();
    left.extend(remove(&term.files));
    left
}

/// Deletes those of `files` that exist; what could not go.
fn remove(files: &[PathBuf]) -> Vec<String> {
    let gone = |f: &PathBuf| {
        std::fs::remove_file(f)
            .err()
            .map(|e| format!("{}: {e}", f.display()))
    };
    files
        .iter()
        .filter(|f| f.exists())
        .filter_map(gone)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_console_stays_in_conhost_and_runs_the_gates_script() {
        let c = crate::config::load().expect("loads").g19_product.console;
        let first = c.args.first().map(String::as_str);
        assert_eq!(first, Some("-ForceNoHandoff"), "never the default terminal");
        assert!(c.args.last().is_some_and(|a| a == INPUT), "{:?}", c.args);
    }

    #[test]
    fn a_console_with_no_window_did_not_run_only_once_its_files_went() {
        let why = || "no ConsoleWindowClass window after 9 ms".to_string();
        assert_eq!(unshown::<()>(why(), &[]), Ok(Err(why())));
        let kept = unshown::<()>(why(), &["a.ps1: in use".into()]).expect_err("a file stayed");
        assert!(
            kept.contains("a.ps1: in use") && kept.contains("9 ms"),
            "{kept}"
        );
    }
}
