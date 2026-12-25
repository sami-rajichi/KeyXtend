//! What the actor logs: one line a look, naming the kind alone; never an address, a version or a server's words.

use std::cell::RefCell;
use std::fmt::{self, Write as _};
use std::sync::Once;

use kx_module_api::WriteError;
use kx_module_api::ports::{AppVersion, LINK_SCHEME, NewsError};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use super::super::Msg;
use super::rig::{MINE, NEWER, Rig};

thread_local! {
    /// Every line logged on this thread while `lines_of` runs here.
    static SEEN: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Installs the capture for the whole test binary, once.
static INSTALL: Once = Once::new();

/// Each line `f` logs on this thread, its fields joined.
fn lines_of(f: impl FnOnce()) -> Vec<String> {
    INSTALL.call_once(|| {
        // Only this file sets a capture in this test binary, so the first call installs it.
        let _ = tracing::subscriber::set_global_default(Lines);
    });
    SEEN.with(|seen| *seen.borrow_mut() = Some(Vec::new()));
    f();
    SEEN.with(|seen| seen.borrow_mut().take().unwrap_or_default())
}

/// Hands each line to the thread that logs it.
struct Lines;

/// Joins a line's fields, each as its debug text.
#[derive(Default)]
struct Recorder(String);

impl Visit for Recorder {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

impl Subscriber for Lines {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut line = Recorder::default();
        event.record(&mut line);
        SEEN.with(|seen| seen.borrow_mut().as_mut().map(|l| l.push(line.0.clone())));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

#[test]
fn each_look_logs_one_line_of_its_kind_and_nothing_it_read() {
    let cases = [
        (Ok(NEWER), "newer"),
        (Ok(MINE), "newest"),
        (Ok(AppVersion::new(0, 7, 61)), "older"),
        (Err(NewsError::Host), "elsewhere"),
        (Err(NewsError::TooBig), "too large"),
        (Err(NewsError::BadFile), "names no version"),
        (Err(NewsError::Net), "no connection"),
    ];
    for (answer, kind) in cases {
        let lines = lines_of(|| {
            let mut rig = Rig::new("off", MINE);
            rig.fakes.news.set(answer);
            rig.send(Msg::LookNow);
        });
        assert_eq!(lines.len(), 1, "{answer:?}: {lines:?}");
        assert!(lines[0].contains(kind), "{answer:?}: {}", lines[0]);
        let read = [LINK_SCHEME, "github", "0.7.61", "1.3.0"];
        assert!(read.iter().all(|r| !lines[0].contains(r)), "{}", lines[0]);
    }
}

#[test]
fn an_answer_that_is_not_saved_logs_its_kind() {
    let lines = lines_of(|| {
        let mut rig = Rig::new("ask", MINE);
        rig.host.sink.refuse(Some(WriteError::Unsaved));
        rig.answer(&rig.one(), false);
    });
    assert_eq!(lines.len(), 1, "{lines:?}");
    let kind = WriteError::Unsaved.kind();
    assert!(lines[0].contains(kind), "{}", lines[0]);
}
