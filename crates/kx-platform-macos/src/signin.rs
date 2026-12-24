//! Start at sign-in on macOS (ADR-0110): the app itself as a login item, from macOS 13 and from an app bundle only. The
//! system starts it without our flag, so no setting ends it and the item is there only while the start is on.

#[cfg(target_os = "macos")]
mod service;

#[cfg(target_os = "macos")]
pub use service::MacSignIn;

use kx_platform::ui::SignInState;
use std::ffi::OsStr;
use std::path::Path;

/// The extension of an app bundle's folder.
const BUNDLE: &str = "app";

/// `SMAppServiceStatus`, as `ServiceManagement`'s header numbers it.
mod status {
    pub(super) const NOT_REGISTERED: isize = 0;
    pub(super) const ENABLED: isize = 1;
    pub(super) const REQUIRES_APPROVAL: isize = 2;
    pub(super) const NOT_FOUND: isize = 3;
}

/// What the login item's `status` says; `None` for one this version does not know. An app never added is "not found"
/// on some versions, and "requires approval" is the person's own off in System Settings.
fn state(status: isize) -> Option<SignInState> {
    match status {
        status::NOT_REGISTERED | status::NOT_FOUND => Some(SignInState::Absent),
        status::ENABLED => Some(SignInState::Always),
        status::REQUIRES_APPROVAL => Some(SignInState::TurnedOff),
        _ => None,
    }
}

/// Whether `remove` asks the login item with `status` to go: not one that is not there, nor one the person turned off,
/// which holds that choice. One with a status this version does not know may still start the app.
fn goes(status: isize) -> bool {
    !matches!(
        state(status),
        Some(SignInState::Absent | SignInState::TurnedOff)
    )
}

/// True when the program runs from an app bundle at `path`; macOS keeps no login item for a bare program.
fn bundled(path: &Path) -> bool {
    path.extension() == Some(OsStr::new(BUNDLE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_status_has_its_state_and_a_new_one_none() {
        let all = [
            (0, Some(SignInState::Absent)),
            (1, Some(SignInState::Always)),
            (2, Some(SignInState::TurnedOff)),
            (3, Some(SignInState::Absent)),
            (4, None),
            (-1, None),
        ];
        for (status, want) in all {
            assert_eq!(state(status), want, "{status}");
        }
    }

    #[test]
    fn an_item_turned_off_or_not_there_is_left_and_any_other_is_asked_to_go() {
        let all = [
            (0, false),
            (1, true),
            (2, false),
            (3, false),
            (4, true),
            (-1, true),
        ];
        for (status, want) in all {
            assert_eq!(goes(status), want, "{status}");
        }
    }

    #[test]
    fn only_an_app_bundle_can_have_a_login_item() {
        assert!(bundled(Path::new("/Applications/KeyXtend.app")));
        assert!(!bundled(Path::new("/opt/keyxtend/target/debug")));
        assert!(!bundled(Path::new("")));
    }
}
