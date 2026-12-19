//! Each scripted worker has a pipe of its own, as each real worker is a process of its own: an old worker's goodbye
//! closes only its own notes, never the next worker's.

use super::*;
use crate::worker::NetFrames;
use kx_ipc::{NetAsk, NetNote};

/// A worker started from `script`, with its notes taken as a stream takes them.
fn hired(script: &Script<NetFrames>) -> (FakeWorker<NetFrames>, Receiver<Frame<NetFrames>>) {
    let launch = Launch {
        args: Vec::new(),
        memory_mb: 1,
    };
    let mut worker = script.spawn(&launch).expect("the worker starts");
    let notes = worker.notes();
    (worker, notes)
}

#[test]
fn an_old_workers_goodbye_leaves_the_next_workers_pipe_open() {
    let script = Script::default();
    let (mut old, _old_notes) = hired(&script);
    let (mut live, notes) = hired(&script);
    old.send(NetAsk::Bye);
    old.end();
    let done = NetNote::Done { id: 1 };
    script.say(Ok(done.clone()));
    assert!(notes.try_recv() == Ok(Ok(done)), "the live worker hears");
    assert_eq!(live.code(Duration::ZERO), None, "the live worker runs");
    let quit = Some(u32::from(CLEAN_EXIT));
    assert_eq!(old.code(Duration::ZERO), quit, "the old worker quit");
}

#[test]
fn a_scripted_quit_ends_only_the_live_worker() {
    let script = Script::default();
    let (mut old, _old_notes) = hired(&script);
    old.send(NetAsk::Bye);
    let (mut live, notes) = hired(&script);
    script.quit(7);
    assert!(notes.try_recv().is_err(), "the live worker's notes close");
    assert_eq!(live.code(Duration::ZERO), Some(7));
    let quit = Some(u32::from(CLEAN_EXIT));
    assert_eq!(old.code(Duration::ZERO), quit, "the old worker's own exit");
}
