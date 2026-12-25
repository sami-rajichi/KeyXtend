//! Quit on Features and system (P15): one click takes the tray's one quit path, Settings' waiting change first, on
//! every system and on a section a newer version saved, as it changes no setting.

use super::{SetRig, id};
use kx_module_api::HostOs;
use kx_ui::Request;
use kx_ui::settings_acts as acts;

/// The kernel, which owns Features and system.
const OWNER: &str = "kernel";
/// The Quit row's key and act.
const QUIT: &str = "quit";

/// Clicks the Quit row on the page that shows it.
fn quit(r: &SetRig) -> bool {
    let row = r.find(QUIT);
    assert_eq!(
        (&row["owner"], &row["kind"], &row["action"]),
        (&OWNER.into(), &"button".into(), &QUIT.into())
    );
    r.act(acts::PRESS, OWNER, QUIT, 0)
}

#[test]
fn quit_asks_the_app_once_as_the_trays_quit_does() {
    for os in [HostOs::Windows, HostOs::Linux, HostOs::MacOs] {
        let r = SetRig::on(os);
        assert!(quit(&r), "{os:?}");
        assert_eq!(r.sent(), [Request::Quit], "{os:?}");
        assert!(!quit(&r), "{os:?}: asked already");
        assert!(!r.rig.hub.quit(), "{os:?}: the same path");
        assert!(r.sent().is_empty(), "{os:?}");
    }
}

#[test]
fn quit_sends_a_waiting_change_first() {
    let r = SetRig::new();
    r.go("scroll");
    assert!(r.act(acts::STEP, "scroll", "slow", 1));
    assert!(quit(&r));
    let sent = r.sent();
    let [Request::SetValues { owner, .. }, Request::Quit] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    assert_eq!(owner.as_str(), "scroll");
}

/// Plan edge 4 reads a newer section only; Quit changes no setting, so it still quits there.
#[test]
fn quit_still_quits_on_a_section_a_newer_version_saved() {
    let r = SetRig::new();
    r.desk.newer(id(OWNER));
    r.go("system");
    assert_eq!(r.view()["readOnly"], true);
    assert_eq!(r.row("settings_folder")["readOnly"], true);
    assert_eq!(r.find(QUIT)["readOnly"], false);
    assert!(quit(&r));
    assert_eq!(r.sent(), [Request::Quit]);
}
