//! Qt's cache of compiled QML on the disk (ADR-0108): after the pins a QML file loaded from a folder leaves no compiled
//! copy, where the same load without them leaves one.

use crate::Outcome;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use kx_test_support::tempdir::TempDir;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The variable naming the folder Qt keeps its compiled copies in.
const PATH_VAR: &str = "QML_DISK_CACHE_PATH";
/// The smallest QML file.
const QML: &str = "import QtQml\nQtObject {}\n";

/// A folder Qt is told to keep compiled copies in, beside a QML file to load.
pub struct Watched {
    dir: TempDir,
}

impl Watched {
    /// Names the folder to Qt; call it after the pins, as the clear drops the variable, and before Qt starts.
    pub fn new() -> Result<Self, String> {
        let dir = TempDir::new("qml-cache").map_err(|e| e.to_string())?;
        let watched = Self { dir };
        let path = watched.copies().to_string_lossy().into_owned();
        let set = kx_ui::pin_vars(&[(PATH_VAR, path)]);
        set.then_some(watched).ok_or(format!("{PATH_VAR} not set"))
    }

    /// Where the compiled copies would go.
    fn copies(&self) -> PathBuf {
        self.dir.path().join("copies")
    }

    /// Loads the QML file with a new engine, then checks that Qt kept `want` compiled copies. Qt must have started.
    pub fn keeps(&self, want: usize) -> Outcome {
        let file = self.dir.path().join("x.qml");
        std::fs::write(&file, QML).map_err(|e| e.to_string())?;
        let failed = Arc::new(AtomicBool::new(false));
        let mut engine = QQmlApplicationEngine::new();
        let mut e = engine.as_mut().ok_or("the engine did not start")?;
        let seen = Arc::clone(&failed);
        let heard = e
            .as_mut()
            .on_object_creation_failed(move |_, _| seen.store(true, Ordering::Relaxed));
        e.load(&QUrl::from_local_file(&QString::from(
            &*file.to_string_lossy(),
        )));
        drop(heard);
        if failed.load(Ordering::Relaxed) {
            return Err("the QML file did not load".into());
        }
        let kept = std::fs::read_dir(self.copies()).map_or(0, Iterator::count);
        (kept == want)
            .then_some(())
            .ok_or_else(|| format!("Qt kept {kept} compiled QML copies, not {want}"))
    }
}

/// The run without the pins, whose Qt keeps a copy, so that none with them means something.
pub fn unpinned() -> Outcome {
    let _ = kx_ui::harden_qt(None);
    let watched = Watched::new()?;
    let _app = QGuiApplication::new();
    watched.keeps(1)
}
