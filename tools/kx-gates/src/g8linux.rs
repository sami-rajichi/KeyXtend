//! G8 on Linux (P15, ADR-0070): it starts the unpacked app, times it to its first shown window, reads its private
//! memory once warm and its idle share of one core, then ends it as a user would; one JSON line says how it went.
#![cfg(target_os = "linux")]

mod shown;

use std::path::Path;
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::budget::{self, Part};
use crate::g8lincfg::{self, Cfg};
use crate::procfs;

/// The command line that runs it.
pub const COMMAND: [&str; 2] = ["g8", "linux"];
/// The `/proc` files of a process's memory and CPU time.
const ROLLUP: &str = "smaps_rollup";
const STAT: &str = "stat";

/// What the started copy measured.
struct Measured {
    start_to_log_ms: Option<f64>,
    log_to_guarded_ms: Option<f64>,
    memory: procfs::Private,
    memory_at_ms: f64,
    core_pct: Option<f64>,
}

/// Runs the gate and prints its line; fails when a budget does or the run broke off.
#[allow(
    clippy::print_stdout,
    reason = "The result line on stdout is this tool's output."
)]
pub fn main() -> ExitCode {
    match run() {
        Ok(v) => {
            println!("{v}");
            if v["pass"] == json!(true) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<Value, String> {
    let cfg = g8lincfg::read(&g8lincfg::dir())?;
    let (program, g) = (cfg.program(), &cfg.g8);
    let watch = shown::Watch::open()?;
    let (at_us, at) = (budget::now_us(), Instant::now());
    let mut child = Command::new(&program)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{}: {e}", program.display()))?;
    let pid = child.id();
    let gone = || !matches!(child.try_wait(), Ok(None));
    let shown_at = watch.first(pid, ms(g.start_wait_ms), ms(g.look_ms), gone);
    eprintln!(
        "G8 linux: started {} (pid {pid}); shown after {:?} ms",
        program.display(),
        shown_ms(at, shown_at)
    );
    let measured = measure(&cfg, &mut child, at_us, shown_at);
    let copy = end(&cfg, &program, &mut child);
    let m = measured.map_err(|e| format!("{e}; the copy {copy}"))?;
    let parts = parts(&cfg, shown_ms(at, shown_at), &m);
    let about: Value = cfg
        .linux
        .about
        .iter()
        .map(|k| (k.clone(), json!(std::env::var(k).ok())))
        .collect();
    Ok(json!({
        "gate": "G8 linux", "program": program, "about": about, "start_to_log_ms": m.start_to_log_ms,
        "log_to_guarded_ms": m.log_to_guarded_ms, "memory_at_ms": m.memory_at_ms, "parts": parts, "copy": copy,
        "pass": budget::all_pass(&parts) && copy == QUIT,
    }))
}

/// Start to the first shown window, in ms.
fn shown_ms(at: Instant, shown_at: Option<Instant>) -> Option<f64> {
    shown_at.map(|t| budget::ms(t.saturating_duration_since(at)))
}

/// The start-up log, the memory once warm and the idle CPU of the started copy, which must stay running throughout.
fn measure(
    cfg: &Cfg,
    child: &mut Child,
    at_us: i64,
    shown: Option<Instant>,
) -> Result<Measured, String> {
    let g = &cfg.g8;
    let shown = shown.ok_or_else(|| format!("no window showed within {} ms", g.start_wait_ms))?;
    let (start_to_log_ms, log_to_guarded_ms) = log_span(cfg, at_us).unzip();
    std::thread::sleep((shown + ms(g.warm_ms)).saturating_duration_since(Instant::now()));
    running(child)?;
    let memory = read(cfg, child.id(), ROLLUP, procfs::private)?;
    let memory_at_ms = budget::ms(shown.elapsed());
    std::thread::sleep(ms(g.idle_settle_ms));
    let ticks = || read(cfg, child.id(), STAT, procfs::ticks);
    let (before, from) = (ticks()?, Instant::now());
    std::thread::sleep(ms(g.idle_ms));
    let used = ticks()?.saturating_sub(before);
    running(child)?;
    let cpu = procfs::cpu_ms(used, cfg.linux.ticks_per_s);
    let core_pct = cpu.and_then(|c| budget::core_pct(c, budget::ms(from.elapsed())));
    Ok(Measured {
        start_to_log_ms,
        log_to_guarded_ms,
        memory,
        memory_at_ms,
        core_pct,
    })
}

/// Start to the log's start line, and that line to the guard's, in ms, from this run's lines; none if they never came.
fn log_span(cfg: &Cfg, since_us: i64) -> Option<(f64, f64)> {
    let (g, file) = (&cfg.g8, cfg.log(|k| std::env::var(k).ok())?);
    let until = Instant::now() + ms(g.start_wait_ms);
    loop {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        if let Some((from, to)) =
            budget::span_since_us(&text, since_us, &g.log_start, &g.log_guarded)
        {
            return Some((
                budget::ms_between(since_us, from),
                budget::ms_between(from, to),
            ));
        }
        if Instant::now() >= until {
            return None;
        }
        std::thread::sleep(ms(g.look_ms));
    }
}

/// `/proc/<pid>/<name>` as `parse` reads it.
fn read<T>(cfg: &Cfg, pid: u32, name: &str, parse: fn(&str) -> Option<T>) -> Result<T, String> {
    let path = Path::new(&cfg.linux.proc).join(pid.to_string()).join(name);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&text).ok_or_else(|| format!("{}: not as proc(5) lays it out", path.display()))
}

/// An error once the copy has ended.
fn running(child: &mut Child) -> Result<(), String> {
    match child.try_wait() {
        Ok(None) => Ok(()),
        _ => Err("the copy ended before G8 did; was another copy running?".into()),
    }
}

/// What ending the copy did: it quit when asked, was killed after `quit_wait_ms`, or had ended already.
const QUIT: &str = "quit when asked";
const KILLED: &str = "killed, as it did not quit";
const ENDED: &str = "had ended before";

/// Ends the copy by `program --quit`, as a user's second start does, killing it and the asker when it does not go in
/// time.
fn end(cfg: &Cfg, program: &Path, child: &mut Child) -> &'static str {
    if !matches!(child.try_wait(), Ok(None)) {
        return ENDED;
    }
    let mut asker = Command::new(program)
        .arg(&cfg.linux.quit)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn();
    let until = Instant::now() + ms(cfg.linux.quit_wait_ms);
    let mut how = KILLED;
    while asker.is_ok() && Instant::now() < until {
        if !matches!(child.try_wait(), Ok(None)) {
            how = QUIT;
            break;
        }
        std::thread::sleep(ms(cfg.g8.look_ms));
    }
    // Neither the asker nor the copy outlives the gate.
    for c in asker.iter_mut().chain([child]) {
        if matches!(c.try_wait(), Ok(None)) {
            let _ = c.kill();
        }
        let _ = c.wait();
    }
    how
}

/// ADR-0070's budgets against what the run measured.
fn parts(cfg: &Cfg, shown_ms: Option<f64>, m: &Measured) -> Vec<Part> {
    let g = &cfg.g8;
    vec![
        Part::at_most("start_ms", shown_ms, g.start_ms),
        Part::at_most("memory_mb", Some(m.memory.resident_mb), g.memory_mb),
        Part::at_most("commit_mb", Some(m.memory.committed_mb), g.commit_mb),
        Part::at_most("idle_core_pct", m.core_pct, g.idle_core_pct),
    ]
}

/// `n` ms.
fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
