//! What lets a live test bear another app's copy, which may come between a write and its note or read: the test writes
//! again, `TRIES` times in all. A fault of ours fails every try, and one that tells nothing fails at once.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use kx_module_api::ports::ClipNote;

use super::*;

/// How often a test writes before what it saw instead is its failure.
const TRIES: usize = 3;

/// Writes, then gives the first note on `rx` that `wants` within `wait`; it writes again only when other notes came
/// instead. These are dropped, and listed with their content redacted, so a failure shows them.
pub(super) fn hear(
    rx: &Receiver<ClipNote>,
    wait: Duration,
    mut write: impl FnMut(),
    wants: impl Fn(&ClipNote) -> bool,
) -> Option<ClipNote> {
    for _ in 0..TRIES {
        write();
        let other = match first(rx, wait, &wants) {
            Ok(note) => return Some(note),
            Err(other) => other,
        };
        eprintln!(
            "heard instead: {other:?}; images by codec and bytes: {:?}",
            images(&other)
        );
        if other.is_empty() {
            break;
        }
    }
    None
}

/// What `read` finds after a write; it writes again only when `count`, the clipboard's change counter, moved meanwhile.
pub(super) fn read<T>(count: impl Fn() -> u32, mut write: impl FnMut(), read: impl Fn() -> T) -> T {
    let mut once = || {
        write();
        let before = count();
        (read(), count() == before)
    };
    for _ in 1..TRIES {
        if let (got, true) = once() {
            return got;
        }
    }
    once().0
}

/// The first note on `rx` that `wants` within `wait`, or every other note that came.
fn first(
    rx: &Receiver<ClipNote>,
    wait: Duration,
    wants: impl Fn(&ClipNote) -> bool,
) -> Result<ClipNote, Vec<ClipNote>> {
    let end = Instant::now() + wait;
    let mut other = Vec::new();
    while let Ok(note) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
        if wants(&note) {
            return Ok(note);
        }
        other.push(note);
    }
    Err(other)
}

/// Each image part's codec and length in `notes`, which a failure shows to compare with what was written.
fn images(notes: &[ClipNote]) -> Vec<(ImageCodec, usize)> {
    let parts = |n: &ClipNote| match n {
        ClipNote::Copied { parts, .. } => parts.clone(),
        _ => Vec::new(),
    };
    let size = |p: ClipPart| match p {
        ClipPart::Image { codec, bytes } => Some((codec, bytes.expose().len())),
        _ => None,
    };
    notes.iter().flat_map(parts).filter_map(size).collect()
}

mod checks {
    //! Tests of the tries themselves over a channel and a counter, so no clipboard is touched.

    use std::cell::Cell;
    use std::sync::mpsc;

    use super::*;

    /// Another app's copy.
    fn foreign() -> ClipNote {
        ClipNote::Copied {
            parts: vec![ClipPart::Text(Redacted::new("another".to_owned()))],
            app: None,
        }
    }

    /// Hears `Ours` when the watch tells `told` after each write in turn, the last of them after every later one; gives
    /// what was heard and how often it wrote. All is told before it listens, so nothing is waited for.
    fn heard(told: &[&[ClipNote]]) -> (Option<ClipNote>, usize) {
        let (tx, rx) = mpsc::channel();
        let mut writes = 0;
        let write = || {
            let notes = told.get(writes).or(told.last()).unwrap();
            writes += 1;
            for note in *notes {
                tx.send(note.clone()).unwrap();
            }
        };
        let note = hear(&rx, Duration::ZERO, write, |n| *n == ClipNote::Ours);
        (note, writes)
    }

    #[test]
    fn a_note_heard_beside_other_copies_needs_no_second_write() {
        assert_eq!(heard(&[&[ClipNote::Ours]]), (Some(ClipNote::Ours), 1));
        let beside = [foreign(), ClipNote::Ours];
        assert_eq!(heard(&[&beside]), (Some(ClipNote::Ours), 1));
    }

    #[test]
    fn a_foreign_copy_told_instead_has_the_test_write_again() {
        let told: [&[ClipNote]; 2] = [&[foreign()], &[ClipNote::Ours]];
        assert_eq!(heard(&told), (Some(ClipNote::Ours), 2));
    }

    #[test]
    fn a_write_told_wrongly_each_time_fails() {
        assert_eq!(heard(&[&[foreign()]]), (None, TRIES));
    }

    #[test]
    fn a_write_that_is_not_told_at_all_fails_at_once() {
        assert_eq!(heard(&[&[]]), (None, 1));
        let told: [&[ClipNote]; 3] = [&[foreign()], &[], &[ClipNote::Ours]];
        assert_eq!(heard(&told), (None, 2), "nor is it tried on");
    }

    /// Reads what is held when another app copies after each of the first `copies` writes; gives what was read and how
    /// often it wrote.
    fn found(copies: usize) -> (&'static str, usize) {
        let (held, changes, writes) = (Cell::new(""), Cell::new(0), Cell::new(0));
        let put = |text| {
            held.set(text);
            changes.set(changes.get() + 1);
        };
        let write = || {
            writes.set(writes.get() + 1);
            put("ours");
        };
        let read_held = || {
            if writes.get() <= copies {
                put("another");
            }
            held.get()
        };
        (read(|| changes.get(), write, read_held), writes.get())
    }

    #[test]
    fn a_read_is_made_again_only_when_the_clipboard_changed_meanwhile() {
        assert_eq!(found(0), ("ours", 1));
        assert_eq!(found(1), ("ours", 2));
        assert_eq!(
            found(TRIES),
            ("another", TRIES),
            "then it says what it read"
        );
    }
}
