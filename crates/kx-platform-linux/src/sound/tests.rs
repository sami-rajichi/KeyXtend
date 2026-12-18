//! Tests of the Linux speaker: its table, and the mix's samples at set plays; the service's side is in `served`.

#[cfg(target_os = "linux")]
mod served;

use super::mix::{Mix, Voice};
use super::{FRAME, TABLE, Table};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Poll, Wake, Waker};

/// The stream's rate in these tests.
const RATE: u32 = 48_000;

/// The shipped table.
fn table() -> &'static Table {
    TABLE.as_ref().expect("the sound table reads")
}

/// `samples` as a clip's bytes, kept for the program's life as a compiled-in clip is.
fn clip(samples: &[i16]) -> &'static [u8] {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    bytes.leak()
}

/// The samples the mix gives for a request of `frames`; none when nothing plays.
fn heard(mix: &Mix, frames: usize) -> Vec<i16> {
    let mut buf = vec![0; frames * FRAME as usize];
    let Poll::Ready(n) = mix.poll(&mut buf, Waker::noop()) else {
        return Vec::new();
    };
    let pairs = buf[..n].as_chunks::<2>().0.iter();
    pairs.map(|p| i16::from_le_bytes(*p)).collect()
}

/// A mix and a voice of it for clips at `rate`.
fn voice(mix: &Arc<Mix>, rate: u32) -> Voice {
    mix.voice(rate, RATE)
}

#[test]
fn the_shipped_table_reads_and_its_buffer_is_short_and_whole() {
    let t = table();
    assert!(!t.name.is_empty() && !t.name.contains('\0'));
    assert!(!t.role.is_empty() && !t.role.contains('\0'));
    let bytes = t.rate * FRAME / 1000 * t.buffer_ms;
    assert_eq!((t.buffer(), t.buffer() % FRAME), (bytes, 0));
    assert!(t.wait().as_millis() > u128::from(t.buffer_ms));
}

#[test]
fn a_clip_plays_once_at_its_gain_and_then_the_mix_is_silent() {
    let mix = Arc::new(Mix::default());
    let v = voice(&mix, RATE);
    assert_eq!(heard(&mix, 4), [], "nothing plays yet");
    v.play(clip(&[100, -200, 300]), 0.5);
    assert!(v.busy());
    assert_eq!(heard(&mix, 2), [50, -100]);
    assert_eq!(
        heard(&mix, 8),
        [150],
        "only what is left, with no silence after"
    );
    assert!(!v.busy());
    assert_eq!(heard(&mix, 8), []);
}

#[test]
fn voices_add_up_and_never_pass_what_a_sample_holds() {
    let mix = Arc::new(Mix::default());
    let (a, b) = (voice(&mix, RATE), voice(&mix, RATE));
    a.play(clip(&[1000, 30_000, -30_000]), 1.0);
    b.play(clip(&[200, 30_000, -30_000, 7]), 1.0);
    assert_eq!(heard(&mix, 8), [1200, i16::MAX, i16::MIN, 7]);
}

#[test]
fn a_new_play_starts_its_voice_again_and_a_dropped_voice_stops() {
    let mix = Arc::new(Mix::default());
    let v = voice(&mix, RATE);
    v.play(clip(&[1, 2, 3]), 1.0);
    assert_eq!(heard(&mix, 1), [1]);
    v.play(clip(&[9, 8]), 1.0);
    assert_eq!(heard(&mix, 1), [9]);
    drop(v);
    assert_eq!(heard(&mix, 4), []);
}

#[test]
fn a_mix_whose_stream_is_gone_refuses_each_play() {
    let mix = Arc::new(Mix::default());
    let v = voice(&mix, RATE);
    assert!(v.play(clip(&[1]), 1.0));
    mix.end();
    assert!(!v.play(clip(&[2]), 1.0));
}

#[test]
fn a_clip_at_another_rate_keeps_its_length_in_time() {
    let mix = Arc::new(Mix::default());
    let (half, twice) = (voice(&mix, RATE / 2), voice(&mix, RATE * 2));
    half.play(clip(&[0, 100]), 1.0);
    assert_eq!(
        heard(&mix, 8),
        [0, 50, 100, 50],
        "each gap is halved, to silence at the end"
    );
    twice.play(clip(&[1, 2, 3, 4]), 1.0);
    assert_eq!(heard(&mix, 8), [1, 3]);
}

#[test]
fn a_play_wakes_the_stream_that_waits_for_sound() {
    #[derive(Default)]
    struct Count(AtomicUsize);
    impl Wake for Count {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
    let (mix, woken) = (Arc::new(Mix::default()), Arc::new(Count::default()));
    let v = voice(&mix, RATE);
    let waker = Waker::from(Arc::clone(&woken));
    assert_eq!(mix.poll(&mut [0; 8], &waker), Poll::Pending);
    v.play(clip(&[1]), 1.0);
    v.play(clip(&[2]), 1.0);
    assert_eq!(woken.0.load(Ordering::Relaxed), 1, "once per wait");
    assert_eq!(mix.poll(&mut [0; 8], &waker), Poll::Ready(FRAME as usize));
}
