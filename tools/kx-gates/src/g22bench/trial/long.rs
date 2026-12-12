//! The trial's long take: a check clip played over and over until it lasts the longest piece the product's engine
//! hears, so a model whose memory grows with the sound is measured at its worst.
#![cfg(windows)]

use std::path::{Path, PathBuf};

use kx_mod_voice::VoiceSettings;
use kx_module_api::MS_PER_S;

use crate::g22bench::clip;

/// The long clip's file name after the run's own: this mark, the language, then the WAV kind.
const MARK: &str = "-long-";
const KIND: &str = ".wav";

/// The longest piece the engine hears by `s`: `piece_s` of sound cut at a pause, then the `pad_ms` kept after it.
pub(super) fn long_ms(s: &VoiceSettings) -> u32 {
    u32::from(s.piece_s) * MS_PER_S + u32::from(s.pad_ms)
}

/// The long clip's file name for `lang`, after the run's own.
pub(super) fn suffix(lang: &str) -> String {
    format!("{MARK}{lang}{KIND}")
}

/// A long clip written for one take, deleted when dropped.
pub(super) struct LongClip(PathBuf);

impl LongClip {
    /// The clip at `from` played over and over to `ms`, written to `to`.
    pub(super) fn write(from: &Path, ms: u32, to: PathBuf) -> Result<Self, String> {
        let bytes = std::fs::read(from).map_err(|e| format!("{}: {e}", from.display()))?;
        let long = clip::repeated(&bytes, ms)
            .ok_or_else(|| format!("{} is no WAV file", from.display()))?;
        // The guard comes first, so a write that fails halfway leaves nothing.
        let me = Self(to);
        std::fs::write(&me.0, long).map_err(|e| format!("{}: {e}", me.0.display()))?;
        Ok(me)
    }

    /// Where the long clip is.
    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for LongClip {
    fn drop(&mut self) {
        drop(std::fs::remove_file(&self.0));
    }
}
