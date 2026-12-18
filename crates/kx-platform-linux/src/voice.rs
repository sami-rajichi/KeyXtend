//! Voice typing's hosts on Linux (P15, ADR-0101): the processor's real cores and the PC's memory for the speech host,
//! and the disk for the models host. The table and its reads are pure and tested everywhere; the ports are Linux-only.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux hosts read the kernel; tests cover the rules everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod disk;

#[cfg(target_os = "linux")]
pub use disk::LinuxDisk;

use kx_module_api::ports::Memory;
use kx_platform::speech::Hardware;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("voice.toml");

/// The shipped table; a test proves it reads.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The voice table (`voice.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    cores: Cores,
    memory: Mem,
    models: Models,
}

/// Where the processors' topology is.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cores {
    dir: String,
    prefix: String,
    package: String,
    core: String,
}

/// Where and how the memory is told.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mem {
    file: String,
    sep: String,
    total: String,
    free: String,
    unit: String,
    per_mb: u64,
}

/// What a scan hides and the rights of a models folder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Models {
    hidden: String,
    mode: u32,
}

/// What Linux tells the speech host: the real cores, counted once, and the memory at each read; no card, as Linux runs
/// the engine on the processor alone (ADR-0101).
#[derive(Clone, Copy, Debug)]
pub struct LinuxHardware {
    cores: usize,
}

impl LinuxHardware {
    /// Counts the real cores now; every thread counts when the kernel does not tell its cores.
    #[must_use]
    pub fn new() -> Self {
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let told = TABLE
            .as_ref()
            .map(|t| real_cores(&pairs(Path::new(&t.cores.dir), &t.cores)));
        Self {
            cores: told.filter(|n| *n > 0).unwrap_or(threads),
        }
    }
}

impl Default for LinuxHardware {
    fn default() -> Self {
        Self::new()
    }
}

impl Hardware for LinuxHardware {
    fn cores(&self) -> usize {
        self.cores
    }

    fn memory(&self) -> Option<Memory> {
        let t = &TABLE.as_ref()?.memory;
        memory(t, &std::fs::read_to_string(&t.file).ok()?)
    }

    fn driver(&self, _: &str) -> Option<String> {
        None
    }

    #[cfg(target_os = "linux")]
    fn mic(&self) -> bool {
        crate::sound::mic()
    }
}

/// Each processor's package and core under `dir`, as its topology tells them; a processor that does not tell is left
/// out.
fn pairs(dir: &Path, t: &Cores) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let numbered = |name: &str| {
        name.strip_prefix(&t.prefix)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let read = |cpu: &Path, file: &str| {
        Some(
            std::fs::read_to_string(cpu.join(file))
                .ok()?
                .trim()
                .to_owned(),
        )
    };
    let cpus = entries.flatten().map(|e| e.path());
    let cpus = cpus.filter(|p| {
        p.file_name()
            .is_some_and(|n| numbered(&n.to_string_lossy()))
    });
    cpus.filter_map(|cpu| Some((read(&cpu, &t.package)?, read(&cpu, &t.core)?)))
        .collect()
}

/// The real cores among the processors' package and core pairs: two threads of one core count once.
fn real_cores(pairs: &[(String, String)]) -> usize {
    pairs.iter().collect::<BTreeSet<_>>().len()
}

/// The memory `text` tells, in MB; none without both values in the table's unit.
fn memory(t: &Mem, text: &str) -> Option<Memory> {
    let value = |name: &str| {
        text.lines().find_map(|line| {
            let (key, rest) = line.split_once(t.sep.as_str())?;
            let mut parts = rest.split_whitespace();
            let n: u64 = parts.next()?.parse().ok()?;
            (key.trim() == name && parts.next()? == t.unit).then_some(n)
        })
    };
    let mb = |kb: u64| u32::try_from(kb / t.per_mb).unwrap_or(u32::MAX);
    let (total, free) = (value(&t.total)?, value(&t.free)?);
    Some(Memory {
        total_mb: mb(total),
        free_mb: mb(free),
    })
}

#[cfg(test)]
mod tests;
