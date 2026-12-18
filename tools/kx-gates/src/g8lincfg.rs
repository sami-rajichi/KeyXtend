//! G8 on Linux's settings: `[g8linux]` from kx-gates-linux.toml, with Linux's own start and memory limits (ADR-0096),
//! and the other limits and waits of `[g8]` from kx-gates-p3.toml, the one home of ADR-0070's numbers. Pure, so tested
//! on every system.
#![cfg(any(target_os = "linux", test))]
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Off Linux only its parsing is built, for its tests."
    )
)]

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// G8 on Linux's own settings file, and the file that holds `[g8]`.
pub const FILE: &str = "kx-gates-linux.toml";
pub const LIMITS_FILE: &str = "kx-gates-p3.toml";

/// `[g8linux]`: the copy G8 starts and how it is ended and read.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Linux {
    /// The program; a relative path starts at the settings folder.
    pub program: String,
    /// The argument that ends a running copy, and the longest wait for its end, in ms.
    pub quit: String,
    pub quit_wait_ms: u64,
    /// The data folder's variable, the home's, and the data folder within the home.
    pub data_env: String,
    pub home_env: String,
    pub home_data: Vec<String>,
    /// The log within the data folder.
    pub log: Vec<String>,
    /// Where the kernel shows processes, and its clock ticks a second.
    pub proc: String,
    pub ticks_per_s: u32,
    /// The session's variables the result names.
    pub about: Vec<String>,
    /// Linux's own longest start, in ms, and idle memory, in MB, in place of `[g8]`'s (ADR-0096).
    pub start_ms: f64,
    pub memory_mb: f64,
}

/// The part of `[g8]` that G8 on Linux reads; the rest is the Windows gate's.
#[derive(Debug, Clone, Deserialize)]
pub struct Limits {
    /// The longest start, the longest wait for it, and how often it is looked at, in ms.
    pub start_ms: f64,
    pub start_wait_ms: u64,
    pub look_ms: u64,
    /// The log lines that open and close the start-up.
    pub log_start: String,
    pub log_guarded: String,
    /// The rest before the idle reading, its length, and the warm-up before the memory reading, in ms.
    pub idle_settle_ms: u64,
    pub idle_ms: u64,
    pub warm_ms: u64,
    /// The most memory and commit, in MB, and idle CPU, in percent of one core.
    pub memory_mb: f64,
    pub commit_mb: f64,
    pub idle_core_pct: f64,
}

/// Both settings, and the folder they were read from.
#[derive(Debug, Clone)]
pub struct Cfg {
    pub linux: Linux,
    pub g8: Limits,
    pub dir: PathBuf,
}

#[derive(Deserialize)]
struct LinuxFile {
    g8linux: Linux,
}

#[derive(Deserialize)]
struct LimitsFile {
    g8: Limits,
}

/// Parses the two files' texts, read from `dir`; Linux's own start and memory limits take `[g8]`'s place.
pub fn parse(linux: &str, limits: &str, dir: PathBuf) -> Result<Cfg, String> {
    let l: LinuxFile = toml::from_str(linux).map_err(|e| format!("{FILE}: {e}"))?;
    let g: LimitsFile = toml::from_str(limits).map_err(|e| format!("{LIMITS_FILE}: {e}"))?;
    let g8 = Limits {
        start_ms: l.g8linux.start_ms,
        memory_mb: l.g8linux.memory_mb,
        ..g.g8
    };
    Ok(Cfg {
        linux: l.g8linux,
        g8,
        dir,
    })
}

/// Reads both files from `dir`.
pub fn read(dir: &Path) -> Result<Cfg, String> {
    let text = |name: &str| {
        std::fs::read_to_string(dir.join(name))
            .map_err(|e| format!("{}: {e}", dir.join(name).display()))
    };
    parse(&text(FILE)?, &text(LIMITS_FILE)?, dir.to_path_buf())
}

/// The settings folder: the exe's when it holds `FILE`, as an installed copy has it, else this crate's.
pub fn dir() -> PathBuf {
    let exe = std::env::current_exe().ok();
    let beside = exe
        .as_deref()
        .and_then(Path::parent)
        .filter(|d| d.join(FILE).is_file());
    beside.map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        Path::to_path_buf,
    )
}

impl Cfg {
    /// The program to start, a relative path taken from the settings folder.
    pub fn program(&self) -> PathBuf {
        self.dir.join(&self.linux.program)
    }

    /// The product's log, by the variables `var` gives; none without a data folder or a home.
    pub fn log(&self, var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
        let l = &self.linux;
        let data = var(&l.data_env)
            .filter(|d| !d.is_empty())
            .map(PathBuf::from);
        let home = || {
            var(&l.home_env).map(|h| l.home_data.iter().fold(PathBuf::from(h), |p, d| p.join(d)))
        };
        let base = data.or_else(home)?;
        Some(l.log.iter().fold(base, |p, part| p.join(part)))
    }
}

#[cfg(test)]
mod tests;
