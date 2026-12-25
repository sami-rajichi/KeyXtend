//! What the copy that is filmed hears of the system itself: light or dark as its command line says, the language the tray
//! icon's menu speaks as the pose has it, and a start at sign-in, so nothing of this PC shows.

use super::pose::Poses;
use kx_platform::ui::{SignIn, SignInState, SysLook, SystemLook, UiError, WatchGuard};
use kx_ui::Hub;
use std::sync::Arc;

/// The system's look, but light or dark as asked.
pub struct Toned {
    /// The system's own.
    pub look: Arc<dyn SystemLook>,
    /// Apps are dark.
    pub dark: bool,
}

/// `look`, `dark` as asked.
fn toned(look: SysLook, dark: bool) -> SysLook {
    SysLook { dark, ..look }
}

impl SystemLook for Toned {
    fn read(&self) -> SysLook {
        toned(self.look.read(), self.dark)
    }

    fn watch(&self, on_change: Box<dyn Fn(SysLook) + Send>) -> Result<WatchGuard, UiError> {
        let dark = self.dark;
        let changed = move |look| on_change(toned(look, dark));
        self.look.watch(Box::new(changed))
    }

    fn ui_language(&self) -> String {
        self.look.ui_language()
    }
}

/// The system's look with the display language of the pose; its own while the pose names none.
pub struct Spoken {
    /// The look.
    pub look: Arc<dyn SystemLook>,
    /// The poses.
    pub poses: Arc<Poses>,
}

impl SystemLook for Spoken {
    fn read(&self) -> SysLook {
        self.look.read()
    }

    fn watch(&self, on_change: Box<dyn Fn(SysLook) + Send>) -> Result<WatchGuard, UiError> {
        self.look.watch(on_change)
    }

    fn ui_language(&self) -> String {
        let own = self.poses.now().beside.speaks;
        own.unwrap_or_else(|| self.look.ui_language())
    }
}

/// Has the tray icon's menu in `hub` speak what each pose of `poses` says.
pub fn follow(poses: &Poses, hub: Arc<Hub>) {
    poses.hear(Box::new(move |_| hub.follow_system()));
}

/// An entry that starts this copy, as the installer's does; a change asks nothing of the system.
pub struct Starts;

impl SignIn for Starts {
    fn state(&self) -> Result<SignInState, UiError> {
        Ok(SignInState::Starts)
    }

    fn add(&self) -> Result<(), UiError> {
        Ok(())
    }

    fn remove(&self) -> Result<(), UiError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::pose::tests::told;
    use kx_platform_fake::FakeSystemLook;
    use kx_test_support::tempdir::TempDir;
    use std::sync::Mutex;

    /// A system whose apps are dark or not, with a pointer of its own size.
    fn system(dark: bool) -> SysLook {
        SysLook {
            dark,
            pointer_px: 48,
            ..SysLook::default()
        }
    }

    #[test]
    fn only_light_or_dark_is_as_asked_and_the_rest_is_the_systems_own() {
        let real = Arc::new(FakeSystemLook::new());
        for (is, dark) in [(false, true), (true, false), (true, true)] {
            real.set(system(is));
            let posed = Toned {
                look: real.clone(),
                dark,
            };
            assert_eq!(posed.read(), system(dark));
            assert_eq!(posed.ui_language(), real.ui_language());
        }
    }

    #[test]
    fn the_menus_language_is_the_poses_and_the_systems_own_without_one() {
        let dir = TempDir::new("posed-system").expect("a folder");
        let poses = Poses::open(told(dir.path(), "number = 1"));
        let real = Arc::new(FakeSystemLook::new());
        real.set(system(true));
        let spoken = Spoken {
            look: real.clone(),
            poses: Arc::clone(&poses),
        };
        assert_eq!(spoken.ui_language(), real.ui_language());
        assert_eq!(spoken.read(), system(true));
        told(dir.path(), "number = 2\nspeaks = \"ar\"");
        poses.look();
        assert_eq!(spoken.ui_language(), "ar");
    }

    #[test]
    fn a_change_of_the_system_meanwhile_leaves_it_as_asked() {
        let real = Arc::new(FakeSystemLook::new());
        let posed = Toned {
            look: real.clone(),
            dark: true,
        };
        let heard = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&heard);
        let guard = posed.watch(Box::new(move |look| into.lock().unwrap().push(look)));
        real.set(system(false));
        drop(guard.expect("a watch"));
        real.set(system(false));
        assert_eq!(*heard.lock().unwrap(), [system(true)]);
    }

    #[test]
    fn the_start_at_sign_in_shows_on_and_a_change_leaves_it() {
        assert!(Starts.offered() && !Starts.adds_at_first());
        assert_eq!((Starts.add(), Starts.remove()), (Ok(()), Ok(())));
        assert_eq!(Starts.state(), Ok(SignInState::Starts));
    }
}
