//! The speaker on Linux (P15, ADR-0103): the shared speaker thread over `PulseAudio`'s protocol, which `PipeWire`
//! serves too, and whether that service knows a microphone. The table and the mix are pure and tested everywhere; the service's side is Linux-only.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux speaker plays the mix; tests cover it everywhere."
    )
)]

mod mix;
#[cfg(target_os = "linux")]
mod pulse;

#[cfg(target_os = "linux")]
pub use pulse::LinuxSpeaker;
#[cfg(target_os = "linux")]
pub(crate) use pulse::mic;

use kx_module_api::MS_PER_S;
use kx_platform::ui::Clip;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("sound.toml");

/// The shipped table; a test proves it reads, and without it nothing plays.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The speaker's table (`sound.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    name: String,
    role: String,
    rate: u32,
    buffer_ms: u32,
    wait_ms: u64,
}

impl Table {
    /// The longest wait for the service's answer.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// The bytes of sound that wait in the service.
    fn buffer(&self) -> u32 {
        let frames = u64::from(self.rate) * u64::from(self.buffer_ms) / u64::from(MS_PER_S);
        u32::try_from(frames).map_or(u32::MAX, |f| f.saturating_mul(FRAME))
    }
}

/// The bytes of one sample frame, as every clip has them.
const FRAME: u32 = Clip::CHANNELS as u32 * Clip::SAMPLE_BYTES as u32;

#[cfg(test)]
mod tests;
