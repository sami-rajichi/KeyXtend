//! Our own hidden copy, such as voice's Copy, comes back after Paste at once (ADR-0073): the watch tells it as ours by
//! the run's token, so the text is pasted over it and the copy put back hidden, never kept. A hidden copy carrying
//! another run's token is a foreign mark and still refuses.

use kx_module_api::ports::ClipboardWriter;
use kx_platform_fake::{FakeClipboardWriter, WriteKind};
use toml::Value;

use super::super::rig::Rig;
use super::{SAID, holding, lend, lent, round_trip};
use crate::fixture::text;

/// What voice's Copy puts on the clipboard.
const COPIED: &str = "dictated";
/// The most characters a capped rig reads back, `back_chars`' least.
const CHARS: usize = 1000;

/// `writer` writes `said` hidden, as voice's Copy does, and the watch tells it.
fn copy_hidden(rig: &mut Rig, writer: &FakeClipboardWriter, said: &str) {
    writer.write(&[text(said)], rig.settings.wait()).unwrap();
    rig.fakes.clip.echo(writer);
    rig.pump();
}

/// The watch tells the history's own last write, its echo.
fn echo(rig: &mut Rig) {
    let writer = rig.fakes.writer.clone();
    rig.fakes.clip.echo(&writer);
    rig.pump();
}

#[test]
fn our_own_hidden_copy_is_pasted_over_and_put_back_hidden_never_kept() {
    let mut rig = Rig::new();
    let voice = rig.fakes.clip.writer();
    copy_hidden(&mut rig, &voice, COPIED);
    assert_eq!(round_trip(&mut rig), [text(COPIED)], "put back");
    assert_eq!(lent(&rig), [true]);
    let kinds = rig.fakes.writer.kinds();
    assert_eq!(kinds, [WriteKind::Lent, WriteKind::Marked], "still hidden");
    echo(&mut rig);
    assert_eq!(
        round_trip(&mut rig),
        [text(COPIED)],
        "again, after its echo"
    );
    rig.open();
    assert!(rig.titles().is_empty(), "never kept");
}

#[test]
fn our_own_copy_made_during_the_gap_stays_and_comes_back_next() {
    let mut rig = holding(vec![text("kept")]);
    let voice = rig.fakes.clip.writer();
    lend(&mut rig);
    echo(&mut rig);
    rig.answer(true);
    copy_hidden(&mut rig, &voice, COPIED);
    rig.advance(rig.settings.paste_gap());
    let writes = rig.fakes.writer.writes();
    assert_eq!(writes.last(), Some(&vec![text(SAID)]), "the copy stays");
    assert_eq!(round_trip(&mut rig), [text(COPIED)]);
}

#[test]
fn our_own_copy_past_back_chars_is_typed() {
    let chars = Value::Integer(CHARS.try_into().unwrap());
    let mut rig = Rig::build(|_, host| host.put("back_chars", chars));
    let voice = rig.fakes.clip.writer();
    copy_hidden(&mut rig, &voice, &"a".repeat(CHARS + 1));
    lend(&mut rig);
    assert_eq!((lent(&rig), rig.fakes.writer.tries()), (vec![false], 0));
    assert_eq!(rig.fakes.clip.take_cap(), Some(CHARS));
}

#[test]
fn a_hidden_copy_with_another_runs_token_refuses_until_another_copy() {
    let mut rig = Rig::new();
    let other = FakeClipboardWriter::new();
    copy_hidden(&mut rig, &other, "hunter2");
    let takes = rig.fakes.clip.takes();
    lend(&mut rig);
    assert_eq!((lent(&rig), rig.fakes.writer.tries()), (vec![false], 0));
    assert_eq!(rig.fakes.clip.takes(), takes, "never read");
    let voice = rig.fakes.clip.writer();
    copy_hidden(&mut rig, &voice, COPIED);
    assert_eq!(round_trip(&mut rig), [text(COPIED)], "ours again");
}
