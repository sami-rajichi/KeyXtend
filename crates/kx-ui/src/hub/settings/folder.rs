//! The folders the window shows: the app hands over the data folder, which holds the settings file, and the licences'
//! one, and the `ui` module's start the platform's reveal behind `OpenFolder` (ADR-0046); a press shows one on a thread
//! of its own. One that did not open says so on its row, as a web page does. No path is logged.

use super::rows::Cx;
use crate::hub::Hub;
use crate::hub::clip::{REVEAL_THREAD, Revealing};
use kx_module_api::page::Action;
use kx_module_api::ports::{FolderPath, FolderReveal};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

impl Hub {
    /// Takes the settings folder from the app, once; a second one is a bug, so it warns and the first stays.
    pub fn set_settings_folder(&self, folder: PathBuf) {
        if self.window.folder.set(folder).is_err() {
            tracing::warn!("the settings folder was handed over twice, so the first stays");
        }
    }

    /// Takes the platform's folder reveal at the `ui` module's start, or lets it go with `None` at its stop.
    pub fn settings_reveal(&self, reveal: Option<Arc<dyn FolderReveal>>) {
        self.window().reveal = reveal;
    }

    /// Shows the settings folder in the file manager; true when it started.
    pub(super) fn settings_folder_show(self: &Arc<Self>) -> bool {
        self.settings_show(self.window.folder.get().cloned(), Action::SettingsFolder)
    }

    /// Shows `folder`, which `act`'s row names, in the file manager; a press while one shows is ignored, so a double tap
    /// opens one window. True when a reveal started; a folder that did not open says so on the row.
    pub(super) fn settings_show(self: &Arc<Self>, folder: Option<PathBuf>, act: Action) -> bool {
        let Some((reveal, folder)) = self.ready(folder, act) else {
            self.settings_missed(act);
            return false;
        };
        let hub = Arc::clone(self);
        apart(&self.window.revealing, REVEAL_THREAD, move || {
            if let Err(e) = reveal.show(&folder) {
                tracing::warn!(?act, error = %e, "a folder did not open");
                hub.settings_missed(act);
            }
        })
    }

    /// The reveal and the checked `folder` for it; `None`, with why in the log, when `act` has nothing to show.
    fn ready(
        &self,
        folder: Option<PathBuf>,
        act: Action,
    ) -> Option<(Arc<dyn FolderReveal>, FolderPath)> {
        let Some(reveal) = self.window().reveal.clone() else {
            tracing::warn!(?act, "a folder cannot open, as there is no folder reveal");
            return None;
        };
        let Some(path) = folder else {
            tracing::warn!(?act, "a folder is not known, so it cannot open");
            return None;
        };
        let checked = FolderPath::new(path)
            .inspect_err(|e| tracing::warn!(?act, error = %e, "a folder cannot open"));
        Some((reveal, checked.ok()?))
    }

    /// What `act` opens did not open, so its row says so until the next click.
    pub(super) fn settings_missed(&self, act: Action) {
        self.window().missed = Some(act);
        self.settings_reword();
    }
}

/// That the folder behind `act` did not open, by its name; `None` for an act that shows no folder the app named.
pub(super) fn missed(cx: &Cx<'_>, act: Action) -> Option<String> {
    let folder = match act {
        Action::SettingsFolder => cx.folder,
        Action::Licences => cx.about.map(|a| a.licences.as_path()),
        _ => None,
    };
    folder.map(|f| cx.t.set_folder(&short(f)))
}

/// `folder`'s last two names, which tell where it is without the user's own; all of a shorter one.
fn short(folder: &Path) -> String {
    let normal = |c: &Component<'_>| matches!(c, Component::Normal(_));
    let names: Vec<Component<'_>> = folder.components().filter(normal).collect();
    let shown = match names.as_slice() {
        [.., above, last] => Path::new(above).join(last),
        _ => folder.to_path_buf(),
    };
    shown.display().to_string()
}

/// Runs `job` on a thread of its own named `name`, unless the one `busy` marks still runs; true when it started.
pub(super) fn apart(
    busy: &Arc<AtomicBool>,
    name: &str,
    job: impl FnOnce() + Send + 'static,
) -> bool {
    if busy.swap(true, Ordering::SeqCst) {
        return false;
    }
    let done = Revealing(Arc::clone(busy));
    let started = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            let _done = done;
            job();
        });
    started
        .inspect_err(|e| tracing::warn!(error = %e, name, "nothing opened, as no thread started"))
        .is_ok()
}
