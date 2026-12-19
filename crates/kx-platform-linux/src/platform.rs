//! `LinuxPlatform`: the clock and the folders the kernel gets on Linux.

use crate::{Session, dirs};
use kx_module_api::Clock;
use kx_platform::{AppDirs, DirsError, PlainPlatform, Platform};
use kx_platform_unix::scroll::Entries;
use std::sync::Arc;
#[cfg(target_os = "linux")]
use {crate::Desktop, crate::wayland::WaylandInput, std::sync::OnceLock};

/// The Linux `Platform`: the shared clock and folders, and the session once read.
#[derive(Debug)]
pub struct LinuxPlatform {
    base: PlainPlatform,
    session: Option<Session>,
    /// Wayland's one input session, which every port that types or scrolls shares.
    #[cfg(target_os = "linux")]
    wayland: OnceLock<WaylandInput>,
    /// What the window guard notes for the scroll target.
    entries: Arc<Entries>,
}

impl LinuxPlatform {
    /// Reads the folders once and starts the clock.
    ///
    /// # Errors
    /// `DirsError` with its cause: the folder table does not parse, or a folder is unknown.
    pub fn new() -> Result<Self, DirsError> {
        Ok(Self::over(PlainPlatform::from_table(dirs::TABLE)?))
    }

    /// The platform over `dirs`, its clock starting now.
    #[cfg(test)]
    fn with(dirs: AppDirs) -> Self {
        Self::over(PlainPlatform::new(dirs))
    }

    /// The platform over `base`, with no session read yet.
    fn over(base: PlainPlatform) -> Self {
        Self {
            base,
            session: None,
            #[cfg(target_os = "linux")]
            wayland: OnceLock::new(),
            entries: Arc::default(),
        }
    }

    /// This platform in `session`, read once at start, so each port picks its X11 or Wayland route from it.
    #[must_use]
    pub fn in_session(self, session: Session) -> Self {
        Self {
            session: Some(session),
            ..self
        }
    }

    /// The session the app runs in; `None` until the start has read it.
    #[must_use]
    pub fn session(&self) -> Option<Session> {
        self.session
    }

    /// What the window guard and the scroll target share.
    #[must_use]
    pub fn entries(&self) -> Arc<Entries> {
        Arc::clone(&self.entries)
    }

    /// Wayland's input session on `desktop`, asked for at the first call with the restore token in the data folder
    /// (ADR-0075).
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn wayland(&self, desktop: Desktop) -> &WaylandInput {
        let data = || self.base.dirs().data_dir().path().to_path_buf();
        self.wayland
            .get_or_init(|| WaylandInput::start(desktop, data()))
    }
}

impl Platform for LinuxPlatform {
    fn clock(&self) -> Arc<dyn Clock> {
        self.base.clock()
    }

    fn dirs(&self) -> &AppDirs {
        self.base.dirs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn it_hands_its_folders_and_one_clock() {
        let dirs = AppDirs {
            exe_dir: PathBuf::from("app"),
            user_dir: PathBuf::from("user"),
        };
        let platform = LinuxPlatform::with(dirs.clone());
        assert_eq!(platform.dirs(), &dirs);
        let (first, second) = (platform.clock().now(), platform.clock().now());
        assert!(second >= first, "both clocks share one start");
    }

    #[test]
    fn it_keeps_the_session_it_is_given() {
        use crate::{Desktop, Server};
        let dirs = AppDirs {
            exe_dir: PathBuf::from("app"),
            user_dir: PathBuf::from("user"),
        };
        let platform = LinuxPlatform::with(dirs);
        assert_eq!(platform.session(), None);
        let session = Session {
            server: Server::Wayland,
            desktop: Desktop::Kde,
        };
        assert_eq!(platform.in_session(session).session(), Some(session));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn it_starts_on_this_system() {
        let platform = LinuxPlatform::new().unwrap();
        assert!(platform.dirs().user_dir.is_absolute());
    }
}
