//! Snip on Linux (P15, ADR-0089): the freeze over `kx_platform::snip::Desk`, whose screens, windows and pointer X11
//! tells and whose pixels come from the X server on X11 and from the Screenshot portal on Wayland, and the system's
//! dialogs through the portal. The maths are pure and tested everywhere; no pixel or path is ever logged.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only Linux freezes through these rules; tests cover them everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod desk;
#[cfg(target_os = "linux")]
mod dialogs;
mod frame;
#[cfg(target_os = "linux")]
mod portal;
#[cfg(target_os = "linux")]
mod root;
mod sheet;

#[cfg(target_os = "linux")]
pub use desk::LinuxDesk;
#[cfg(target_os = "linux")]
pub use dialogs::PortalDialogs;

use kx_module_api::ports::PictureConfig;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("snip.toml");

/// The shipped table; a test proves it reads, and one that does not refuses every freeze and dialog.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The Snip table (`snip.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    settle_ms: u64,
    portal: Portal,
    picture: Picture,
    codes: Codes,
}

/// The portals' waits and what the dialogs show.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Portal {
    wait_ms: u64,
    shot_s: u64,
    title: String,
    glob: String,
}

/// The media worker's limits for one screenshot.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    deadline_ms: u32,
    idle_s: u32,
    memory_mb: u32,
    most_mb: u64,
    restart_ms: u32,
    restart_max_ms: u32,
}

/// The refusal codes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    lost: i32,
    refused: i32,
    unread: i32,
    pixels: i32,
}

impl Table {
    /// How long a freeze waits for our windows to leave the screen.
    fn settle(&self) -> Duration {
        Duration::from_millis(self.settle_ms)
    }
}

impl Portal {
    /// The longest wait for a call that answers at once.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// The longest wait for a screenshot, the user's first yes included.
    fn shot(&self) -> Duration {
        Duration::from_secs(self.shot_s)
    }
}

impl Picture {
    /// The worker's session for a picture whose bitmap holds at most `most` pixels.
    fn session(&self, most: u64) -> PictureConfig {
        PictureConfig {
            deadline_ms: self.deadline_ms,
            idle_s: self.idle_s,
            memory_mb: self.memory_mb,
            max_pixels: most,
            restart_ms: self.restart_ms,
            restart_max_ms: self.restart_max_ms,
        }
    }
}

/// `path` ending in extension `ext`, added unless it is there in any case.
fn typed(path: &Path, ext: &str) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        return path.to_path_buf();
    }
    let mut whole = path.as_os_str().to_owned();
    whole.push(".");
    whole.push(ext);
    PathBuf::from(whole)
}

#[cfg(test)]
mod tests;
