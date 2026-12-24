//! What every run over the stage needs, read once: the settings, what `cargo metadata` printed and Qt's folders, and the
//! files that ship beside the programs.

use super::words::Words;
use super::{Copy, StageConfig, env, notices, qt, voice, words};
use crate::devtools::DevError;
use crate::devtools::config::{self, DevSetup};
use crate::workspace;
use qt::QtDirs;
use std::path::Path;

/// What every run over the stage needs: the settings, what `cargo metadata` printed and Qt's folders.
pub(super) struct Case {
    pub metadata: String,
    pub setup: DevSetup,
    pub config: StageConfig,
    pub qt: QtDirs,
}

impl Case {
    /// Reads the workspace's settings and finds its Qt.
    pub(super) fn here() -> Result<Self, DevError> {
        let metadata = workspace::metadata_json()?;
        let (setup, config) = (config::load(&metadata)?, super::load(&metadata)?);
        let qt = qt::find(&config, env)?;
        qt::mirrored(&qt, config.os()?, &config.qml_dir)?;
        Ok(Self {
            metadata,
            setup,
            config,
            qt,
        })
    }

    /// Gathers the notices of everything the stage ships.
    pub(super) fn notices(&self) -> Result<Vec<Copy>, DevError> {
        notices::make(&self.setup, &self.config, &self.qt, &self.metadata)
    }

    /// The copies of all that ships beside the programs: Microsoft's runtime, X11's helper libraries, the voice files, the
    /// desktop's files, the packs and the notices. A missing one is found before the long builds.
    pub(super) fn beside(&self) -> Result<Vec<Copy>, DevError> {
        let (root, os) = (&self.setup.root, self.config.os()?);
        let mut files = self.notices()?;
        if let Some(runtime) = &os.runtime {
            files.extend(runtime.plan(&runtime.find(env)?, &os.bin()));
        }
        if let Some(xcb) = &os.xcb {
            files.extend(xcb.plan(Path::new(&xcb.from), &os.lib_dir()));
        }
        if os.worker.speaks() {
            files.extend(voice::plan(&self.config.voice, root, &os.bin()));
        }
        files.extend(os.desktop.iter().flat_map(|d| d.plan(root)));
        if os.words {
            files.extend(words::plan(&Words::load(root)?, &os.bin())?);
        }
        Ok(files)
    }
}
