//! The DIB an inserted or put-back PNG goes with, so apps that read only `CF_DIB` get the picture: the media worker
//! makes it within `media_ms` and `max_entry_mb`, and the step or the put-back writes both. A worker down, late or
//! refusing, or a DIB past the cap, leaves the PNG alone with one line logged; an entry that has a DIB goes as it is.

use std::fmt::Display;
use std::mem;

use kx_module_api::Redacted;
use kx_module_api::ports::{ClipPart, DibAsk, ImageCodec, PictureError};

use super::super::Actor;
use super::Paste;
use super::step::{Ready, Run};
use crate::media::{DibJob, Made, Task};

impl Actor {
    /// Asks the media thread for the DIB of `ready`'s PNG, which waits in `run` meanwhile; a stopped thread leaves the
    /// PNG alone.
    pub(super) fn make_dib(&mut self, mut run: Run, ready: Ready) {
        let Some(n) = self.ask_dib(&ready.parts) else {
            return self.write_ready(run, ready);
        };
        run.ready = Some(ready);
        let since = self.ports.clock.now();
        self.paste.state = Paste::Making { run, n, since };
    }

    /// Asks the media thread for the DIB of the PNG in `parts` on the next ask number, shared by inserts and lent
    /// pastes; `None` with no PNG, or with the thread stopped, which is logged.
    pub(in crate::actor) fn ask_dib(&mut self, parts: &[ClipPart]) -> Option<u32> {
        let png = png_of(parts)?;
        self.paste.dib = self.paste.dib.wrapping_add(1);
        let n = self.paste.dib;
        let max_bytes = self.limits.max_entry_bytes;
        let ask = DibAsk { png, max_bytes };
        if self.ports.media.send(Task::Dib(DibJob { n, ask })).is_err() {
            alone(&PictureError::Gone);
            return None;
        }
        Some(n)
    }

    /// Takes the DIB of ask `n`, a lent paste's first: one within the cap goes right after its PNG, else the PNG goes
    /// alone; a late or stray answer is dropped.
    pub(in crate::actor) fn made(&mut self, made: Made) {
        let Some(made) = self.lend_made(made) else {
            return;
        };
        let waits = matches!(self.paste.state, Paste::Making { n, .. } if n == made.n);
        if !waits {
            return;
        }
        let Paste::Making { mut run, .. } = mem::take(&mut self.paste.state) else {
            return;
        };
        let Some(mut ready) = run.ready.take() else {
            return self.step(run);
        };
        add_made(&mut ready.parts, made.dib, self.limits.max_entry_bytes);
        self.write_ready(run, ready);
    }

    /// No DIB came within `media_ms`: the PNG goes alone.
    pub(super) fn dib_late(&mut self, mut run: Run) {
        alone(&PictureError::Timeout);
        match run.ready.take() {
            Some(ready) => self.write_ready(run, ready),
            None => self.step(run),
        }
    }

    /// Writes the entry `ready` holds.
    fn write_ready(&mut self, run: Run, ready: Ready) {
        self.write(run, &ready.parts, Some(ready.step));
    }
}

/// True when `parts` hold a PNG and no DIB, so the insert asks for one.
pub(in crate::actor) fn wants_dib(parts: &[ClipPart]) -> bool {
    let has = |want| parts.iter().any(|p| codec_of(p) == Some(want));
    has(ImageCodec::Png) && !has(ImageCodec::Dib)
}

/// The image codec of `part`, if it is an image.
fn codec_of(part: &ClipPart) -> Option<ImageCodec> {
    match part {
        ClipPart::Image { codec, .. } => Some(*codec),
        _ => None,
    }
}

/// A copy of the PNG's bytes in `parts`, for the worker; the parts keep theirs for the write.
fn png_of(parts: &[ClipPart]) -> Option<Redacted<Vec<u8>>> {
    parts.iter().find_map(|p| match p {
        ClipPart::Image {
            codec: ImageCodec::Png,
            bytes,
        } => Some(bytes.clone()),
        _ => None,
    })
}

/// Puts the worker's `dib` right after the PNG in `parts` when it is within `cap` bytes; else the PNG goes alone.
pub(in crate::actor) fn add_made(
    parts: &mut Vec<ClipPart>,
    dib: Result<Redacted<Vec<u8>>, PictureError>,
    cap: u64,
) {
    match dib {
        Ok(dib) if u64::try_from(dib.expose().len()).is_ok_and(|n| n <= cap) => {
            add_dib(parts, dib);
        }
        Ok(_) => alone(&PictureError::TooBig),
        Err(error) => alone(&error),
    }
}

/// Puts `dib` right after the PNG in `parts`, so the writer sets both.
fn add_dib(parts: &mut Vec<ClipPart>, dib: Redacted<Vec<u8>>) {
    let png = parts
        .iter()
        .position(|p| codec_of(p) == Some(ImageCodec::Png));
    let at = png.map_or(parts.len(), |i| i + 1);
    let codec = ImageCodec::Dib;
    parts.insert(at, ClipPart::Image { codec, bytes: dib });
}

/// Logs why an image went to the clipboard as PNG alone, never its bytes.
pub(in crate::actor) fn alone(why: &dyn Display) {
    tracing::warn!(%why, "an image went to the clipboard as PNG alone");
}
