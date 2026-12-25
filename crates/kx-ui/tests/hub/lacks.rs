//! What a system cannot do at all, as an absent port says: the log names each once a run, as "not on this system", and
//! any other refusal still warns.

use crate::Rig;
use crate::logs::{lines_of, warnings_of};
use crate::snip::aside::settle;
use crate::snip::{Heard, heard, idle, picking, screens};
use kx_module_api::ports::SnipAside;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::UiError;
use kx_ui::snip_acts::CAPTURE;
use kx_ui::{Backdrop, UiSettings};

/// What an absent port answers.
const ABSENT: UiError = UiError::Refused(NOT_BUILT);
/// How a line about something the system lacks starts.
const LACKS: &str = " message=not on this system: ";

/// A rig on a system that can keep no window out of captures and hear no Esc, as Linux.
fn lacking() -> Rig {
    let rig = Rig::new();
    rig.guard.set_shield_error(Some(ABSENT));
    rig.esc.set_error(Some(ABSENT));
    rig
}

/// One whole snip: the keyboard steps aside, each of Snip's windows is made and one of ours shows, then all ends.
fn snip(rig: &Rig, heard: &Heard) {
    heard.aside(SnipAside::Bubble);
    settle(rig);
    heard.shown(rig, picking(1, screens()));
    for window in CAPTURE {
        assert!(!rig.hub.snip_shield(window, window), "still not shielded");
    }
    heard.aside(SnipAside::Back);
    settle(rig);
    heard.shown(rig, idle(2));
}

#[test]
fn each_thing_a_system_cannot_do_is_logged_once_a_run_and_never_as_a_warning() {
    let rig = lacking();
    let heard = heard(&rig);
    let lines = lines_of(|| {
        let warned = warnings_of(|| {
            snip(&rig, &heard);
            snip(&rig, &heard);
        });
        assert_eq!(warned, [""; 0]);
    });
    let lacks: Vec<_> = lines.iter().filter(|l| l.starts_with(LACKS)).collect();
    assert_eq!(lacks.len(), 2, "captures and the Esc key: {lines:?}");
    assert_ne!(lacks[0], lacks[1]);
    assert_eq!(rig.esc.starts(), 0);
}

#[test]
fn a_window_that_shows_while_aside_adds_no_line_of_its_own() {
    let rig = Rig::new();
    let heard = heard(&rig);
    heard.aside(SnipAside::Bubble);
    settle(&rig);
    rig.guard.set_shield_error(Some(ABSENT));
    let title = rig.hub.i18n().text(kx_ui::i18n::keys::WINDOW_KEYBOARD);
    let lines = lines_of(|| {
        assert_eq!(warnings_of(|| rig.hub.aside_window(&title)), [""; 0]);
        assert!(!rig.hub.snip_shield(CAPTURE[0], CAPTURE[0]));
    });
    assert_eq!(lines.len(), 1, "the same thing lacks: {lines:?}");
}

#[test]
fn a_see_through_plate_and_free_memory_are_named_once_too() {
    let (rig, face, mut host) = Rig::with_face();
    let settings = UiSettings {
        backdrop: Backdrop::Mica,
        ..UiSettings::from_defaults().unwrap()
    };
    rig.hub.attach(settings, face, host.handle());
    rig.backdrop.set_error(Some(ABSENT));
    rig.memory.set_error(Some(ABSENT));
    let lines = lines_of(|| {
        for _ in 0..2 {
            assert!(!rig.hub.backdrop("kb"));
            rig.hub.decommit();
        }
    });
    assert!(
        lines.len() == 2 && lines.iter().all(|l| l.starts_with(LACKS)),
        "{lines:?}"
    );
}

#[test]
fn another_refusal_still_warns_after_the_system_said_it_lacks_it() {
    let rig = lacking();
    assert!(!rig.hub.snip_shield(CAPTURE[0], CAPTURE[0]));
    rig.guard.set_shield_error(Some(UiError::Refused(5)));
    let warned = warnings_of(|| assert!(!rig.hub.snip_shield(CAPTURE[0], CAPTURE[0])));
    assert_eq!(warned.len(), 1, "{warned:?}");
}
