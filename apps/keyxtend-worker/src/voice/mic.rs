//! The sound source: the default microphone through `cpal` (WASAPI on Windows, ALSA on Linux), or a fake in tests. It
//! hands each chunk to the job's feed on its own thread, and dropping the open source closes the microphone.

#[cfg(any(windows, target_os = "linux"))]
mod live;

use super::Feed;
use kx_ipc::VoiceFault;
use std::any::Any;

/// The sound's format as the source gives it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Format {
    /// Frames a second.
    pub rate: u32,
    /// Interleaved channels in each frame.
    pub channels: u16,
}

/// An open source: its format, and what keeps it open until dropped.
pub struct Opened {
    /// The format its chunks come in.
    pub format: Format,
    /// Dropping it closes the source.
    pub live: Box<dyn Any>,
}

/// A source of sound for a run.
pub trait Source {
    /// Opens it; each chunk of interleaved samples goes to `feed`, on any thread, until `Opened::live` drops.
    ///
    /// # Errors
    /// `NoMic`, `MicBusy` or `MicRefused` when the microphone cannot open, `Internal` for a format it cannot read.
    fn open(&mut self, feed: Feed) -> Result<Opened, VoiceFault>;
}

/// The default microphone.
pub struct Mic;

#[cfg(any(windows, target_os = "linux"))]
impl Source for Mic {
    fn open(&mut self, feed: Feed) -> Result<Opened, VoiceFault> {
        live::open(feed)
    }
}

/// macOS gets its microphone after a hands-on test there; until then none is found.
#[cfg(not(any(windows, target_os = "linux")))]
impl Source for Mic {
    fn open(&mut self, _: Feed) -> Result<Opened, VoiceFault> {
        Err(VoiceFault::NoMic)
    }
}
