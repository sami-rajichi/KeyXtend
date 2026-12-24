//! The simple way's note (ADR-0108): each way shows its own text with Got it and Don't show again while `[ui]
//! simple_note` is on; Got it and closing it only close it, and Don't show again turns the setting off for good.

use crate::{FakeFace, Rig};
use kx_module_api::{Notice, NoticeAsk, WriteError, keys};
use kx_test_support::host::FakeHost;
use kx_ui::{SIMPLE_ROW, SimpleWay, UiSettings};
use std::sync::Arc;

/// Each way, with the notice key its text has.
const WAYS: [(SimpleWay, &str); 2] = [
    (SimpleWay::Installed, keys::SIMPLE_INSTALLED),
    (SimpleWay::Portable, keys::SIMPLE_PORTABLE),
];

/// A rig whose `ui` module started with the note `on` or off, the host behind its handle.
fn started(on: bool) -> (Rig, Arc<FakeFace>, FakeHost) {
    let (rig, face, mut host) = Rig::with_face();
    let settings = UiSettings {
        simple_note: on,
        ..UiSettings::from_defaults().unwrap()
    };
    rig.hub
        .attach(settings, Arc::clone(&face) as _, host.handle());
    (rig, face, host)
}

/// The note shown for the installed copy, by its id.
fn shown(rig: &Rig) -> u64 {
    rig.hub.tell_simple(SimpleWay::Installed);
    rig.hub.take_notices()[0].id
}

/// The setting the handle saved, or the default while nothing was written.
fn saved(host: &FakeHost) -> bool {
    host.sink.read_as::<UiSettings>().unwrap().simple_note
}

#[test]
fn each_way_shows_its_own_text_with_got_it_first_then_dont_show_again() {
    for (way, key) in WAYS {
        let (rig, _face, _host) = started(true);
        rig.hub.tell_simple(way);
        let notes = rig.hub.take_notices();
        assert_eq!(notes.len(), 1, "{way:?}");
        let note = Notice {
            ask: Some(&NoticeAsk::GOT_IT_NO_MORE),
            ..Notice::plain(key)
        };
        assert_eq!(notes[0].text, rig.hub.i18n().notice(&note), "{way:?}");
        let ask = notes[0].ask.as_ref().unwrap();
        assert_eq!(
            (ask.yes.as_str(), ask.no.as_str()),
            ("Got it", "Don't show again")
        );
        assert!(!notes[0].retry && ask.picks.is_empty());
    }
}

#[test]
fn the_note_shows_nothing_while_the_setting_is_off() {
    let (rig, _face, _host) = started(false);
    for (way, _) in WAYS {
        rig.hub.tell_simple(way);
    }
    assert_eq!(rig.hub.take_notices(), []);
}

#[test]
fn dont_show_again_turns_the_setting_off_for_good_and_says_so_to_the_hub() {
    let (rig, _face, host) = started(true);
    assert!(saved(&host), "on as shipped");
    let id = shown(&rig);
    assert!(rig.hub.answer(id, false));
    assert!(!saved(&host), "saved off");
    assert!(!rig.hub.settings().simple_note, "and off this run");
    let writes = host.sink.writes();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].1.keys().collect::<Vec<_>>(), [SIMPLE_ROW]);
    rig.hub.tell_simple(SimpleWay::Portable);
    assert!(rig.hub.take_notices().is_empty(), "never again");
}

#[test]
fn got_it_and_closing_it_by_neither_button_only_close_it() {
    for got_it in [true, false] {
        let (rig, _face, host) = started(true);
        let id = shown(&rig);
        if got_it {
            assert!(rig.hub.answer(id, true));
        } else {
            rig.hub.dismiss(id);
        }
        assert!(rig.hub.shown_notices().is_empty(), "it closed");
        assert!(host.sink.writes().is_empty(), "nothing written");
        assert!(rig.hub.settings().simple_note);
    }
}

#[test]
fn an_unsaved_answer_holds_this_run_and_a_refused_one_keeps_the_note_on() {
    let (rig, _face, host) = started(true);
    host.sink.refuse(Some(WriteError::Unsaved));
    assert!(rig.hub.answer(shown(&rig), false));
    assert!(!rig.hub.settings().simple_note, "off for this run");
    let (rig, _face, host) = started(true);
    host.sink.refuse(Some(WriteError::Refused(kx_ui::ID)));
    assert!(rig.hub.answer(shown(&rig), false));
    assert!(rig.hub.settings().simple_note, "a refusal changes nothing");
}

#[test]
fn no_on_another_question_turns_nothing_off() {
    let (rig, _face, host) = started(true);
    rig.hub.notice(Notice {
        ask: Some(&NoticeAsk::YES_NO),
        ..Notice::plain(keys::NEWS_ASK)
    });
    let id = rig.hub.take_notices()[0].id;
    assert!(rig.hub.answer(id, false));
    assert_eq!(host.sink.writes(), []);
    assert!(rig.hub.settings().simple_note);
}
