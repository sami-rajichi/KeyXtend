//! A new system scale that running programs are not told of, as on KDE (P14): one notice says it comes at the next
//! start, Quit quits as the tray's does, and Later only closes it.

use crate::Rig;
use kx_module_api::keys;
use kx_ui::{Request, Wake};

/// The requests the app took, but for the answers it hears of every question.
fn asked(rig: &Rig) -> Vec<Request> {
    let other = |r: &Request| !matches!(r, Request::Answered { .. });
    rig.requests.try_iter().filter(other).collect()
}

#[test]
fn a_new_scale_shows_one_notice_however_often_it_changes() {
    let rig = Rig::new();
    assert!(rig.guard.rescale(), "the hub hears the guard");
    assert_eq!(rig.wakes(), [Wake::Notices]);
    assert!(rig.guard.rescale(), "before it shows");
    let shown = rig.hub.take_notices();
    let i18n = rig.hub.i18n();
    let notice = kx_module_api::Notice::plain(keys::SCALE_WAITS);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].text, i18n.notice(&notice));
    let ask = shown[0].ask.as_ref().unwrap();
    assert_eq!((ask.yes.as_str(), ask.no.as_str()), ("Quit", "Later"));
    assert!(!shown[0].retry && ask.picks.is_empty());
    assert!(rig.guard.rescale(), "while it shows");
    assert_eq!(rig.hub.take_notices().len(), 0);
}

#[test]
fn quit_on_it_quits_the_app_and_later_only_closes_it() {
    for (yes, want) in [(true, vec![Request::Quit]), (false, Vec::new())] {
        let rig = Rig::new();
        assert!(rig.guard.rescale());
        let id = rig.hub.take_notices()[0].id;
        assert!(rig.hub.answer(id, yes));
        assert_eq!(asked(&rig), want, "{yes}");
        assert_eq!(rig.hub.shown_notices().len(), 0, "it closed");
    }
}

#[test]
fn closing_it_by_neither_button_quits_nothing_and_the_next_scale_tells_again() {
    let rig = Rig::new();
    assert!(rig.guard.rescale());
    let id = rig.hub.take_notices()[0].id;
    rig.hub.dismiss(id);
    assert_eq!(asked(&rig), []);
    assert!(rig.guard.rescale());
    assert_eq!(rig.hub.take_notices().len(), 1);
}

#[test]
fn yes_on_another_question_never_quits() {
    let rig = Rig::new();
    let question = kx_module_api::Notice {
        ask: Some(&kx_module_api::NoticeAsk::YES_NO),
        ..kx_module_api::Notice::plain(keys::NEWS_ASK)
    };
    rig.hub.notice(question);
    let id = rig.hub.take_notices()[0].id;
    assert!(rig.hub.answer(id, true));
    assert_eq!(asked(&rig), []);
}
