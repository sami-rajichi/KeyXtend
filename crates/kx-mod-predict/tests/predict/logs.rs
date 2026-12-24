//! The actor's logs carry counts and error kinds only: never a typed word, a learned word, an email or a saved one.

use crate::rig::{Rig, plant};
use kx_mod_predict::learn::{LearnFormatError, Learner};
use kx_mod_predict::{Msg, OTHER_LANGUAGE, PredictSettings, STOPPED_LINE};
use kx_module_api::ports::{FieldKind, PanelLine, SealedError, WordsAsk};
use kx_module_api::{Redacted, Zeroizing};
use std::cell::RefCell;
use std::fmt::{self, Write as _};
use std::sync::Once;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

/// The texts the test types, none of which may reach a log.
const SECRETS: [&str; 3] = ["hello", "alex@x.org", "مرحبا"];

thread_local! {
    /// Every field of every line logged on this thread while `lines_of` runs here.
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
fn no_log_line_shows_a_typed_word_a_learned_word_or_an_email() {
    let lines = lines_of(|| {
        let mut rig = Rig::build(|f, _| plant(f, "en", &["hello", "مرحبا"]));
        rig.lang("en");
        rig.focus(FieldKind::Text);
        rig.typed("hel");
        rig.ask(WordsAsk::Forget);
        rig.pick(0);
        rig.typed("lo مرحبا alex@x.org ");
        rig.fakes.store.fail_save(SealedError::Io);
        rig.lang("ar");
        rig.stop();
    });
    assert!(lines.iter().any(|l| l.contains(STOPPED_LINE)), "{lines:?}");
    for line in &lines {
        for secret in SECRETS {
            assert!(!line.contains(secret), "{line}");
        }
    }
}

#[test]
fn the_stopped_line_shows_the_words_sent_under_a_name_the_log_prints() {
    // `typed` is a sensitive name part, so the app's log would print that count redacted.
    let lines = lines_of(|| {
        let mut rig = Rig::build(|f, _| plant(f, "en", &["hello"]));
        rig.lang("en");
        rig.focus(FieldKind::Text);
        rig.typed("hel");
        rig.pick(0);
        rig.stop();
    });
    let stopped = lines.iter().find(|l| l.contains(STOPPED_LINE)).unwrap();
    assert!(stopped.contains("sent=1 "), "{stopped}");
    assert!(!stopped.contains("typed="), "{stopped}");
}

#[test]
fn the_stopped_line_counts_what_ended_words() {
    let lines = lines_of(|| {
        let mut rig = Rig::new();
        rig.lang("en");
        for kind in [FieldKind::Text, FieldKind::None] {
            rig.focus(kind);
        }
        rig.fakes.field.turn(FieldKind::None);
        rig.told();
        rig.send(Msg::Pressed(true));
        rig.send(Msg::Pressed(false));
        rig.stop();
    });
    let stopped = lines.iter().find(|l| l.contains(STOPPED_LINE)).unwrap();
    assert!(stopped.contains("boxes=2 clicks=1 "), "{stopped}");
}

#[test]
fn a_domain_chip_then_a_space_counts_one_email() {
    let lines = lines_of(|| {
        let mut rig = Rig::new();
        rig.lang("en");
        rig.focus(FieldKind::Text);
        rig.typed("alex@g");
        rig.pick(0);
        rig.typed("mail.com");
        rig.typed(" ");
        rig.stop();
    });
    let stopped = lines.iter().find(|l| l.contains(STOPPED_LINE)).unwrap();
    assert!(stopped.contains("emails=1 "), "{stopped}");
}

#[test]
fn a_longer_address_after_a_domain_chip_counts_one_email() {
    let lines = lines_of(|| {
        let mut rig = Rig::new();
        rig.lang("en");
        rig.focus(FieldKind::Text);
        rig.typed("x@y");
        rig.pick(0);
        rig.typed("ahoo.com");
        rig.typed(".br ");
        rig.stop();
    });
    let stopped = lines.iter().find(|l| l.contains(STOPPED_LINE)).unwrap();
    assert!(stopped.contains("emails=1 "), "{stopped}");
}

#[test]
fn a_learner_that_does_not_read_logs_why() {
    let name = kx_mod_predict::learned_blob("en").unwrap();
    let damaged = lines_of(|| {
        let mut rig = Rig::build(|f, _| f.store.plant(&name, b"junk".to_vec()));
        rig.lang("en");
    });
    let why = LearnFormatError::BadMagic.to_string();
    assert!(damaged.iter().any(|l| l.contains(&why)), "{damaged:?}");
    let cfg = PredictSettings::from_defaults().unwrap().learn_config();
    let other = lines_of(|| {
        let mut rig = Rig::build(|f, _| {
            let fr = Learner::new("fr", cfg).unwrap();
            f.store.plant(&name, fr.to_bytes());
        });
        rig.lang("en");
    });
    assert!(
        other.iter().any(|l| l.contains(OTHER_LANGUAGE)),
        "{other:?}"
    );
}

#[test]
fn no_log_line_shows_a_search_lines_text() {
    let search = |text: &str| PanelLine::Search(Redacted::new(text.to_owned()));
    let lines = lines_of(|| {
        let mut rig = Rig::build(|f, _| plant(f, "en", &["hello"]));
        rig.lang("en");
        rig.line(search("hel"));
        rig.pick(0);
        rig.line(search("hello "));
        rig.line(search("alex@x.org مرحبا"));
        rig.send(Msg::Pressed(false));
        rig.line(PanelLine::Private);
        rig.line(PanelLine::None);
        rig.stop();
    });
    assert!(lines.iter().any(|l| l.contains(STOPPED_LINE)), "{lines:?}");
    for line in &lines {
        for secret in SECRETS {
            assert!(!line.contains(secret), "{line}");
        }
    }
}

#[test]
fn no_log_line_shows_a_saved_email() {
    let saved = "alex@notebook.org";
    let lines = lines_of(|| {
        let mut rig = Rig::new();
        rig.lang("en");
        rig.focus(FieldKind::Text);
        let emails = vec![Redacted::new(Zeroizing::new(saved.to_owned()))];
        rig.send(Msg::Saved(emails));
        rig.typed("@@");
        rig.pick(0);
        rig.typed(saved);
        rig.typed(" sa");
        rig.pick(0);
        rig.fakes.store.fail_save(SealedError::Io);
        rig.typed(&format!("mi@notebook.org {saved} "));
        rig.stop();
    });
    assert!(lines.iter().any(|l| l.contains(STOPPED_LINE)), "{lines:?}");
    assert!(lines.iter().all(|l| !l.contains(saved)), "{lines:?}");
}
