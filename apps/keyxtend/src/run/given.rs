//! What a run is given before it starts any other thread: the `[ui]` settings, peeked as the store will load them,
//! its hold on the session, and Qt's environment prepared from them.

use super::{ExitCode, fail};
use crate::qt::Prepared;
use keyxtend::UI_ACCESS;
use keyxtend::args::Flags;
use keyxtend::copy::{self, Reach, Start};
use keyxtend::hidden::Probed;
use keyxtend::os::{Os, OsPlatform};
use kx_module_api::SettingsError;
use kx_platform::Platform;
use kx_platform::ui::{Claim, Command};
use kx_settings::{Files, peek_section};
use kx_ui::UiSettings;
use std::path::Path;
use std::thread;

/// The `[ui]` settings the `probed` run peeks in `files`, as the store will load them, for the single-copy reach and
/// Qt's start; the defaults when hidden.
///
/// # Errors
/// When the compiled-in `[ui]` defaults do not read.
pub(super) fn peek_ui(probed: &Probed, files: &Files) -> Result<UiSettings, SettingsError> {
    let peeked = probed.run.peek(files);
    peek_section::<UiSettings>(peeked.as_ref(), kx_ui::ID, &kx_ui::SPEC)
}

/// This copy's hold on the session for `command`, reaching a running copy as `ui` says, and whether it ended a stuck
/// one; only a copy that is to run needs `platform` to show windows. Else the code the app ends with.
pub(super) fn claimed(
    platform: &OsPlatform,
    command: Command,
    flags: &Flags,
    ui: &UiSettings,
) -> Result<(Box<dyn Claim>, bool), ExitCode> {
    let (instance, reach) = (platform.instance(), Reach::of(ui));
    match copy::begin(&*instance, command, flags.named, reach, thread::sleep) {
        Start::Run { claim, ended } => match platform.can_run() {
            Ok(()) => Ok((claim, ended)),
            Err(e) => Err(fail(&e)),
        },
        Start::Done => Err(ExitCode::SUCCESS),
        Start::Unanswered(e) => Err(fail(&format!("another copy runs but did not answer: {e}"))),
        Start::Blind => Err(fail(&copy::BLIND)),
    }
}

/// What this copy runs with: the command line's flags, the data folder's probe, the folder Qt loads from in the
/// uiAccess build, and Qt's prepared environment.
pub(super) struct Given<'a> {
    pub flags: &'a Flags,
    pub probed: &'a Probed,
    pub pinned: Option<&'a Path>,
    pub qt: Prepared,
}

impl<'a> Given<'a> {
    /// The run given `flags` and `probed`, with Qt's environment prepared from the `[ui]` settings `ui` over
    /// `platform`. Call it while this thread is the only one, before the copy listens.
    pub fn prepare(
        flags: &'a Flags,
        probed: &'a Probed,
        platform: &'a OsPlatform,
        ui: UiSettings,
    ) -> Self {
        let pinned = UI_ACCESS.then(|| platform.dirs().exe_dir.as_path());
        let qt = crate::qt::prepare(pinned, OsPlatform::gpu, ui);
        Self {
            flags,
            probed,
            pinned,
            qt,
        }
    }
}
