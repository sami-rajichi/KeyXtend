//! What sounds now: each voice's clip, its place in it and its gain, added into one stream of mono 16-bit samples. It
//! says when nothing plays, so the service's buffer runs empty and the next click starts at once.

use super::FRAME;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};

/// A place in a clip counts frames in its upper half and parts of one in its lower half.
const PLACE_BITS: u32 = u32::BITS;
/// The parts of a frame a place counts.
const PARTS: f64 = u32::MAX as f64 + 1.0;
/// The bytes of a frame, for slices.
const BYTES: usize = FRAME as usize;

/// The mix the voices play into and the stream reads from.
#[derive(Debug, Default)]
pub(super) struct Mix(Mutex<State>);

/// Each voice by its number, who waits for sound, and whether the stream is gone.
#[derive(Debug, Default)]
struct State {
    voices: BTreeMap<u32, Option<Playing>>,
    made: u32,
    waits: Option<Waker>,
    over: bool,
}

/// A clip on its way out.
#[derive(Debug)]
struct Playing {
    samples: &'static [u8],
    /// The next place to read, and how far each frame of the stream moves it.
    at: u64,
    step: u64,
    gain: f64,
}

/// A voice of the mix, which falls silent when dropped.
#[derive(Debug)]
pub(super) struct Voice {
    mix: Arc<Mix>,
    id: u32,
    step: u64,
}

impl Mix {
    /// A silent voice for clips at `rate` frames a second, in a stream of `out` frames a second.
    pub(super) fn voice(self: &Arc<Self>, rate: u32, out: u32) -> Voice {
        let mut s = self.state();
        s.made = s.made.wrapping_add(1);
        let id = s.made;
        s.voices.insert(id, None);
        let step = (u64::from(rate) << PLACE_BITS) / u64::from(out.max(1));
        Voice {
            mix: Arc::clone(self),
            id,
            step,
        }
    }

    /// Fills `buf` with what plays and gives the bytes written, up to the end of the last clip. With nothing playing
    /// it wakes `waker` at the next play.
    pub(super) fn poll(&self, buf: &mut [u8], waker: &Waker) -> Poll<usize> {
        let mut s = self.state();
        let left = s.voices.values().flatten().map(Playing::left).max();
        let frames = left.unwrap_or(0).min(buf.len() / BYTES);
        if frames == 0 {
            s.waits = Some(waker.clone());
            return Poll::Pending;
        }
        let filled = frames * BYTES;
        for out in buf[..filled].as_chunks_mut::<BYTES>().0 {
            let sum: f64 = s.voices.values_mut().flatten().map(Playing::next).sum();
            *out = pcm(sum).to_le_bytes();
        }
        for voice in s.voices.values_mut() {
            voice.take_if(|p| p.left() == 0);
        }
        Poll::Ready(filled)
    }

    /// Notes that no stream reads the mix any more, so each later play is refused.
    pub(super) fn end(&self) {
        self.state().over = true;
    }

    /// The state, whole even if a holder panicked.
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Voice {
    /// Plays `samples` from their start at `gain`, in place of what it played; false once no stream reads the mix.
    pub(super) fn play(&self, samples: &'static [u8], gain: f32) -> bool {
        let playing = Playing {
            samples,
            at: 0,
            step: self.step,
            gain: f64::from(gain),
        };
        let waits = {
            let mut s = self.mix.state();
            if s.over {
                return false;
            }
            s.voices.insert(self.id, Some(playing));
            s.waits.take()
        };
        if let Some(waker) = waits {
            waker.wake();
        }
        true
    }

    /// True while its clip has samples left.
    pub(super) fn busy(&self) -> bool {
        self.mix
            .state()
            .voices
            .get(&self.id)
            .is_some_and(Option::is_some)
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        self.mix.state().voices.remove(&self.id);
    }
}

impl Playing {
    /// The stream's frames until its clip ends.
    fn left(&self) -> usize {
        let frames = u64::try_from(self.samples.len() / BYTES).unwrap_or(u64::MAX);
        let parts = (frames << PLACE_BITS).saturating_sub(self.at);
        usize::try_from(parts.div_ceil(self.step.max(1))).unwrap_or(usize::MAX)
    }

    /// Its sample for the stream's next frame, between its two nearest ones, at its gain; silence past its end.
    fn next(&mut self) -> f64 {
        let frame = usize::try_from(self.at >> PLACE_BITS).unwrap_or(usize::MAX);
        let part = u32::try_from(self.at & u64::from(u32::MAX)).map_or(0.0, f64::from) / PARTS;
        self.at = self.at.saturating_add(self.step);
        let (a, b) = (self.sample(frame), self.sample(frame.saturating_add(1)));
        (a + (b - a) * part) * self.gain
    }

    /// Sample `frame` of the clip; silence past its end.
    fn sample(&self, frame: usize) -> f64 {
        let pair = self.samples.as_chunks::<BYTES>().0.get(frame);
        pair.map_or(0.0, |b| f64::from(i16::from_le_bytes(*b)))
    }
}

/// A sum of samples as one, held within what 16 bits take.
#[allow(clippy::cast_possible_truncation, reason = "clamped to an i16's range")]
fn pcm(sum: f64) -> i16 {
    sum.round().clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
}
