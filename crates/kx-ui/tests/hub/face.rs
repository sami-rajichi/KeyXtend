//! The keyboard side: the face's JSON and actions, redraws, the guard, the window's shape and the pointer.

use crate::{Rig, main_screen};
use kx_module_api::keys;
use kx_module_api::ports::{FaceAction, FaceError, FaceReply, KeyId, Point, Rect};
use kx_platform::ui::{FocusToken, UiError};
use kx_platform_fake::GuardCall;
use kx_ui::i18n::keys::WINDOW_SETTINGS;
use kx_ui::{Area, Redraw, Resize, Wake};

#[test]
fn without_a_face_there_is_nothing_to_draw_or_do() {
    let rig = Rig::new();
    assert_eq!(
        (rig.hub.board_json(), rig.hub.state_json()),
        ("null".into(), "null".into())
    );
    assert_eq!(rig.hub.act(FaceAction::Relabel), Redraw::default());
}

#[test]
fn the_face_draws_and_says_what_to_redraw() {
    let (rig, face, _host) = Rig::with_face();
    assert_eq!(rig.hub.board_json(), r#"{"board":1}"#);
    assert_eq!(rig.hub.state_json(), r#"{"state":1}"#);
    face.answer(Ok(FaceReply {
        board: true,
        ..FaceReply::default()
    }));
    let redraw = rig.hub.act(FaceAction::Bigger);
    assert_eq!(
        redraw,
        Redraw {
            board: true,
            ..Redraw::default()
        }
    );
    assert_eq!(
        redraw.to_json(),
        r#"{"board":true,"state":false,"holding":false}"#
    );
    assert_eq!(face.acts(), [FaceAction::Bigger]);
}

#[test]
fn a_notice_in_the_reply_goes_to_the_banner() {
    let (rig, face, _host) = Rig::with_face();
    let reply = FaceReply {
        state: true,
        notice: Some(keys::KEYS_NOT_SENT),
        ..FaceReply::default()
    };
    face.answer(Ok(reply));
    let id = KeyId::new("a");
    assert!(rig.hub.act(FaceAction::Tap { id, back: false }).state);
    assert_eq!(rig.wakes(), [Wake::Notices]);
    let shown = rig.hub.take_notices();
    assert_eq!(shown.len(), 1);
    assert!(!shown[0].retry);
}

#[test]
fn a_refused_action_redraws_nothing() {
    let (rig, face, _host) = Rig::with_face();
    face.answer(Err(FaceError::NoChoice(9)));
    assert_eq!(
        rig.hub.act(FaceAction::LangPick { index: 9 }),
        Redraw::default()
    );
    assert!(rig.hub.take_notices().is_empty());
}

#[test]
fn a_panel_key_carries_the_page_rows_setting() {
    let (rig, face, _host) = Rig::with_face();
    rig.hub.panel_key("down");
    let rows = rig.hub.settings().page_rows;
    assert_eq!(
        face.acts(),
        [FaceAction::PanelKey {
            key: KeyId::new("down"),
            rows
        }]
    );
}

#[test]
fn a_click_on_a_line_sends_the_aim_and_answers_its_redraw() {
    let (rig, face, _host) = Rig::with_face();
    rig.hub.aim_panel();
    assert_eq!(face.acts(), [FaceAction::AimPanel]);
}

#[test]
fn a_placed_window_carries_the_screens_the_port_reports_and_its_corners_overhang() {
    let (rig, face, _host) = Rig::with_face();
    let rect = Rect {
        x: 10,
        y: 20,
        w: 900,
        h: 300,
    };
    rig.hub.placed(rect, 10.0);
    let screens = vec![main_screen()];
    let want = FaceAction::Placed {
        rect,
        screens,
        overhang: 10.0,
    };
    assert_eq!(face.acts(), [want]);
}

#[test]
fn a_resize_follows_the_pointer_in_physical_pixels() {
    let (rig, face, _host) = Rig::with_face();
    rig.hub.resize(Resize::Begin);
    rig.screens.set_cursor(Point { x: 50, y: 60 });
    rig.hub.resize(Resize::At);
    rig.hub.resize(Resize::End);
    let want = [
        FaceAction::ResizeBegin { x: 5, y: 6 },
        FaceAction::ResizeAt { x: 50, y: 60 },
        FaceAction::ResizeEnd,
    ];
    assert_eq!(face.acts(), want);
}

#[test]
fn an_unknown_pointer_sends_no_resize_step() {
    let (rig, face, _host) = Rig::with_face();
    rig.screens.set_cursor_error(Some(UiError::Refused(5)));
    assert_eq!(rig.hub.cursor(), None);
    assert_eq!(rig.hub.resize(Resize::At), Redraw::default());
    assert!(face.acts().is_empty());
}

#[test]
fn the_window_is_cut_to_its_boxes_rounded_outwards() {
    let rig = Rig::new();
    let boxes = [Area {
        x: 0.5,
        y: 0.0,
        w: 10.0,
        h: 4.2,
    }];
    assert!(rig.hub.shape("kb", &boxes, 2.0));
    let cut = GuardCall::Shape(
        "kb".into(),
        vec![Rect {
            x: 1,
            y: 0,
            w: 20,
            h: 9,
        }],
    );
    assert!(rig.guard.calls().contains(&cut));
    rig.guard.set_error(Some(UiError::NoWindow));
    assert!(!rig.hub.shape("kb", &boxes, 2.0), "not shown yet");
    rig.guard.set_error(Some(UiError::Refused(3)));
    assert!(!rig.hub.shape("kb", &boxes, 2.0));
}

#[test]
fn a_shown_window_is_lifted_alone_by_its_title() {
    let rig = Rig::new();
    assert!(rig.hub.lift_alone("tip"));
    assert!(
        rig.guard
            .calls()
            .contains(&GuardCall::LiftAlone("tip".into()))
    );
    rig.guard.set_error(Some(UiError::NoWindow));
    assert!(!rig.hub.lift_alone("tip"), "not shown");
    rig.guard.set_error(Some(UiError::Refused(4)));
    assert!(!rig.hub.lift_alone("tip"));
}

#[test]
fn the_guard_tries_until_a_window_shows_then_gives_the_focus_back_once() {
    let rig = Rig::new();
    let app = FocusToken::new(42);
    rig.guard.set_last_front(Some(app));
    let tries = rig.hub.settings().guard_tries;
    assert!(rig.hub.guard(1, None), "no window yet");
    rig.guard.set_count(2);
    assert!(!rig.hub.guard(2, Some("menu")));
    let calls = rig.guard.calls();
    let runs: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, GuardCall::GuardOwn(..)))
        .collect();
    let snips = crate::snip::order::spared(&rig);
    let menu = GuardCall::GuardOwn(snips.clone(), Some("menu".into()));
    assert_eq!(
        runs,
        [&GuardCall::GuardOwn(snips, None), &menu],
        "the window just shown comes last"
    );
    let settings = rig.hub.i18n().text(WINDOW_SETTINGS);
    let backs: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c, GuardCall::GiveBack(..)))
        .collect();
    let back = GuardCall::GiveBack(Some(settings), Some(app));
    assert_eq!(backs, [&back], "no start-up token: the last front window");
    assert!(tries > 2);
}

#[test]
fn the_guard_stops_after_its_last_try_or_an_error() {
    let rig = Rig::new();
    let tries = rig.hub.settings().guard_tries;
    assert!(!rig.hub.guard(tries, None), "out of tries");
    rig.guard.set_error(Some(UiError::Refused(1)));
    assert!(!rig.hub.guard(1, None));
    let backs = rig
        .guard
        .calls()
        .iter()
        .filter(|c| matches!(c, GuardCall::GiveBack(..)))
        .count();
    assert_eq!(backs, 2);
}

#[test]
fn the_face_may_send_a_notice_or_read_the_texts_while_it_acts_or_answers() {
    let (rig, _face, _host) = Rig::with_face();
    let hub = std::sync::Arc::clone(&rig.hub);
    let face = std::sync::Arc::new(Echo(hub));
    let mut host = kx_test_support::host::FakeHost::new(&kx_ui::MANIFEST);
    rig.hub.attach(
        kx_ui::UiSettings::from_defaults().unwrap(),
        face,
        host.handle(),
    );
    rig.hub.act(FaceAction::Relabel);
    assert_eq!(
        rig.hub.take_notices().len(),
        1,
        "no lock is held while the face acts"
    );
    assert_eq!(
        rig.hub.i18n().lang().tag,
        ECHO_LANG,
        "nor while it names its language"
    );
    assert_ne!(rig.hub.look_json(), "null", "nor while it gives its row");
}

/// The language of the layout `Echo` shows.
const ECHO_LANG: &str = "fr";

/// A face that calls the hub from inside `act`, `lang` and `row_px`, as a failed settings save would send a notice.
struct Echo(std::sync::Arc<kx_ui::Hub>);

impl kx_module_api::ports::KeyboardFace for Echo {
    fn board_json(&self) -> String {
        String::new()
    }

    fn state_json(&self, _: usize) -> String {
        String::new()
    }

    fn lang(&self) -> String {
        let _ = self.0.i18n();
        ECHO_LANG.to_owned()
    }

    fn row_px(&self) -> f64 {
        let _ = self.0.i18n();
        f64::from(crate::board::row())
    }

    fn act(&self, _: FaceAction) -> Result<FaceReply, FaceError> {
        let key = keys::SETTINGS_UNSAVED;
        self.0.notice(kx_module_api::Notice::plain(key));
        Ok(FaceReply {
            state: true,
            ..FaceReply::default()
        })
    }
}
