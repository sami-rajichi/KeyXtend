//! The fake watch tells a write as the platform's would: a hidden write of this clipboard's run as ours, one of
//! another run as marked, a kept one as a copy, and the clipboard holds its text, marked when lent.

use super::super::*;
use kx_module_api::ports::{ClipPart, ClipWait, ClipboardWriter};
use std::sync::mpsc::{self, Receiver};

/// Test values; the real ones come from the clipboard module's settings.
const CFG: ClipConfig = ClipConfig {
    max_bytes: 1024,
    wait: ClipWait {
        open_ms: 100,
        poll_ms: 10,
    },
};

/// A text part.
fn text(t: &str) -> ClipPart {
    ClipPart::Text(Redacted::new(t.to_owned()))
}

/// Starts a watch on `clip` whose notes land in the returned receiver.
fn watch(clip: &FakeClipboard) -> (Box<dyn ClipRun>, Receiver<ClipNote>) {
    let (tx, rx) = mpsc::channel();
    let tell = move |note| drop(tx.send(note));
    (clip.watch(CFG, Box::new(tell)).ok().unwrap(), rx)
}

/// The text the clipboard holds for an unmarked read.
fn held(clip: &FakeClipboard) -> Option<String> {
    let read = clip.unmarked_text(CFG.wait, usize::MAX).unwrap();
    read.map(|t| t.expose().to_string())
}

#[test]
fn a_hidden_write_of_this_run_is_told_as_ours_and_its_text_held() {
    let clip = FakeClipboard::new();
    let (_run, rx) = watch(&clip);
    let writer = clip.writer();
    writer.write(&[text("نسخة")], CFG.wait).unwrap();
    clip.echo(&writer);
    assert_eq!(rx.try_recv(), Ok(ClipNote::Ours));
    assert_eq!(held(&clip).as_deref(), Some("نسخة"));
}

#[test]
fn a_hidden_write_of_another_run_is_told_as_marked() {
    let clip = FakeClipboard::new();
    let (_run, rx) = watch(&clip);
    for other in [FakeClipboardWriter::new(), FakeClipboard::new().writer()] {
        other.write(&[text("x")], CFG.wait).unwrap();
        clip.echo(&other);
        assert_eq!(rx.try_recv(), Ok(ClipNote::Marked { app: None }));
    }
}

#[test]
fn a_kept_write_is_told_as_a_copy_and_a_lent_one_held_marked() {
    let clip = FakeClipboard::new();
    let (_run, rx) = watch(&clip);
    let writer = clip.writer();
    writer.write_kept(&[text("kept")], CFG.wait).unwrap();
    clip.echo(&writer);
    let copy = ClipNote::Copied {
        parts: vec![text("kept")],
        app: None,
    };
    assert_eq!(rx.try_recv(), Ok(copy));
    writer.write_lent(&[text("lent")], CFG.wait).unwrap();
    clip.echo(&writer);
    assert_eq!(rx.try_recv(), Ok(ClipNote::Ours));
    let read = clip.unmarked_text(CFG.wait, usize::MAX);
    assert_eq!(read.err(), Some(ClipError::Marked), "the presence markers");
}

#[test]
fn a_following_writer_sets_the_clipboard_at_each_write_and_tells_nothing() {
    let clip = FakeClipboard::new();
    let (_run, rx) = watch(&clip);
    let writer = clip.writer();
    writer.follow(&clip);
    writer.write(&[text("ours")], CFG.wait).unwrap();
    assert_eq!(held(&clip).as_deref(), Some("ours"));
    writer.write_lent(&[text("lent")], CFG.wait).unwrap();
    writer.queue(Err(ClipError::Busy));
    assert!(writer.write(&[text("refused")], CFG.wait).is_err());
    let read = clip.unmarked_text(CFG.wait, usize::MAX);
    assert_eq!(read.err(), Some(ClipError::Marked), "still the lent text");
    writer.write_kept(&[], CFG.wait).unwrap();
    assert_eq!(held(&clip), None);
    assert!(rx.try_recv().is_err(), "the test tells the notes");
}

#[test]
fn an_io_failure_leaves_only_our_token_and_markers_and_a_busy_or_refused_one_nothing() {
    let clip = FakeClipboard::new();
    let (_run, rx) = watch(&clip);
    clip.set_text(Some("before"));
    let writer = clip.writer();
    writer.follow(&clip);
    for untouched in [ClipError::Busy, ClipError::Refused] {
        writer.queue(Err(untouched));
        assert!(writer.write(&[text("x")], CFG.wait).is_err());
        clip.echo(&writer);
        assert!(rx.try_recv().is_err(), "{untouched:?} changed nothing");
        assert_eq!(held(&clip).as_deref(), Some("before"));
    }
    writer.queue(Err(ClipError::Io));
    assert!(writer.write(&[text("x")], CFG.wait).is_err());
    assert_eq!(held(&clip), None, "emptied");
    clip.echo(&writer);
    assert_eq!(
        rx.try_recv(),
        Ok(ClipNote::Ours),
        "our token and markers alone"
    );
    writer.queue(Err(ClipError::Io));
    assert!(writer.write_kept(&[text("x")], CFG.wait).is_err());
    clip.echo(&writer);
    let cleared = ClipNote::Cleared { app: None };
    assert_eq!(rx.try_recv(), Ok(cleared), "a kept write sets no marker");
}

#[test]
fn a_writer_that_wrote_nothing_tells_nothing() {
    let clip = FakeClipboard::new();
    let (_run, rx) = watch(&clip);
    clip.echo(&clip.writer());
    assert!(rx.try_recv().is_err());
}
