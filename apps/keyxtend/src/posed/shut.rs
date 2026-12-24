//! What a click that a picture never needs must not reach, should one ever land there: the clipboard, the browser, the
//! microphone, the models, the screens and the Snips folder of the person at the PC, and anything on the network.

use crate::boot::Services;
use crate::hidden::Run;
use crate::os::NoKit;
use crate::snip::Ports;
use kx_module_api::ports::{
    AppVersion, ClipConfig, ClipError, ClipNote, ClipPart, ClipRun, ClipWait, Clipboard,
    ClipboardWriter, FileFact, Link, LinkError, News, NewsAsk, NewsError, WebLink,
};
use kx_module_api::{Redacted, Secret};
use kx_platform::absent::{NoCloud, NoModels, NoSpeech};
use std::path::PathBuf;
use std::sync::Arc;

/// Refuses every write, every link and every look for a new version.
pub struct Shut;

impl ClipboardWriter for Shut {
    fn write(&self, _: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        Err(ClipError::Refused)
    }

    fn write_lent(&self, _: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        Err(ClipError::Refused)
    }

    fn write_kept(&self, _: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        Err(ClipError::Refused)
    }
}

impl WebLink for Shut {
    fn open(&self, _: &Link) -> Result<(), LinkError> {
        Err(LinkError::Unavailable)
    }
}

impl News for Shut {
    fn look(&self, _: &NewsAsk) -> Result<AppVersion, NewsError> {
        Err(NewsError::Net)
    }
}

/// `services` without a way to what is the user's own or lies outside this PC, whatever its settings switch on.
#[must_use]
pub fn refusing(mut services: Services) -> Services {
    services.clipboard = Arc::new(Unread(services.clipboard));
    services.writer = Arc::new(Shut);
    services.link = Arc::new(Shut);
    services.news = Arc::new(Shut);
    services.speech = Arc::new(NoSpeech);
    services.cloud = Arc::new(NoCloud);
    services.models = Arc::new(NoModels);
    services.snip = Ports::of(&NoKit, &Run::Normal, services.snip.seal);
    services
}

/// The clipboard without its texts.
pub struct Unread(pub Arc<dyn Clipboard>);

impl Clipboard for Unread {
    fn watch(
        &self,
        cfg: ClipConfig,
        tell: Box<dyn Fn(ClipNote) + Send>,
    ) -> Result<Box<dyn ClipRun>, ClipError> {
        self.0.watch(cfg, tell)
    }

    fn files(&self, paths: &Redacted<Vec<PathBuf>>) -> Vec<FileFact> {
        self.0.files(paths)
    }

    fn text(&self, _: ClipWait, _: usize) -> Result<Option<Secret>, ClipError> {
        Ok(None)
    }

    fn unmarked_text(&self, _: ClipWait, _: usize) -> Result<Option<Secret>, ClipError> {
        Ok(None)
    }
}
