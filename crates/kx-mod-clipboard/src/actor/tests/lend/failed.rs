//! A lent write that failed (ADR-0073): a busy or refused one left the clipboard as it was, so nothing goes back and no
//! note is awaited. One that failed with `Io` after the clipboard was emptied takes its own note as our echo and leaves
//! no echo counted, so a foreign mark after it still makes the next lend type.

use kx_module_api::ports::{ClipError, ClipNote};

use super::super::dib::made;
use super::super::rig::Rig;
use super::{holding, lend, lent};
use crate::fixture::{image, text};

/// The text a password manager copies, marked by number markers alone.
const PRIVATE: &str = "private";

/// A password manager copies `PRIVATE`, marked by number markers alone, and the watch tells it.
fn foreign_mark(rig: &mut Rig) {
    rig.fakes.clip.set_text(Some(PRIVATE));
    rig.push(ClipNote::Marked { app: None });
}

/// The writer's last write, as the watch tells it.
fn echo(rig: &mut Rig) {
    rig.fakes.clip.echo(&rig.fakes.writer);
    rig.pump();
}

#[test]
fn a_failed_write_that_tells_nothing_puts_nothing_back_and_a_foreign_mark_then_types() {
    for error in [ClipError::Busy, ClipError::Refused] {
        let mut rig = holding(vec![text("kept")]);
        rig.fakes.writer.queue(Err(error));
        lend(&mut rig);
        echo(&mut rig);
        foreign_mark(&mut rig);
        lend(&mut rig);
        assert_eq!(lent(&rig), [false, false], "{error:?}");
        let written = rig.fakes.writer.writes();
        assert!(written.is_empty(), "{error:?}: nothing written");
        assert!(rig.pastes().is_empty(), "{error:?}");
    }
}

#[test]
fn an_io_failure_takes_its_own_note_as_ours_and_leaves_no_echo_counted() {
    for kept in [text("kept"), image()] {
        let mut rig = holding(vec![kept]);
        rig.fakes.pics.queue_dib(Ok(made()));
        rig.fakes.writer.queue(Err(ClipError::Io));
        lend(&mut rig);
        // The failed write's note: our token on an emptied clipboard, told before the put-back's.
        rig.push(ClipNote::Ours);
        echo(&mut rig);
        assert_eq!(rig.fakes.writer.writes().len(), 1, "put back once");
        foreign_mark(&mut rig);
        lend(&mut rig);
        assert_eq!(lent(&rig), [false, false], "no echo left to take the mark");
        assert_eq!(rig.fakes.writer.writes().len(), 1, "the mark stays");
    }
}
