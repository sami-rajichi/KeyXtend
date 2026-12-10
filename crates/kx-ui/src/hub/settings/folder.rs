//! Open my settings folder: the app hands over the data folder, which holds the settings file, and the `ui`
//! module's start the platform's reveal behind `OpenFolder` (ADR-0046); a press shows it on a thread of its own. The
//! path never logs.

use crate::hub::Hub;
use crate::hub::clip::{REVEAL_THREAD, Revealing};
use kx_module_api::ports::{FolderPath, FolderReveal};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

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

    /// Shows the settings folder in the file manager; a press while one shows is ignored, so a double tap opens one
    /// window. True when a reveal started.
    pub(super) fn settings_folder_show(&self) -> bool {
        let Some(reveal) = self.window().reveal.clone() else {
            tracing::warn!("the settings folder cannot open, as the folder reveal is not there");
            return false;
        };
        let Some(path) = self.window.folder.get().cloned() else {
            tracing::warn!("the settings folder is not known, so it cannot open");
            return false;
        };
        let folder = match FolderPath::new(path) {
            Ok(folder) => folder,
            Err(e) => {
                tracing::warn!(error = %e, "the settings folder cannot open");
                return false;
            }
        };
        if self.window.revealing.swap(true, Ordering::SeqCst) {
            return false;
        }
        let done = Revealing(Arc::clone(&self.window.revealing));
        let shown = std::thread::Builder::new()
            .name(REVEAL_THREAD.to_owned())
            .spawn(move || {
                let _done = done;
                if let Err(e) = reveal.show(&folder) {
                    tracing::warn!(error = %e, "the settings folder did not open");
                }
            });
        shown
            .inspect_err(|e| tracing::warn!(error = %e, "the settings folder did not open, as no thread started"))
            .is_ok()
    }
}
