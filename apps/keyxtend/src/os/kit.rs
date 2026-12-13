//! Snip's ports where the system has none yet: no freeze, Snips folder, recorder, dialogs or player, so Snip offers no
//! Video and no Save; the Snips folder, made only where Snip ships, comes from the system's own guarded maker.

use crate::snip::{Guarded, Kit};
use kx_module_api::ports::{FileAsk, MediaOpen, MicSeal, Recorder, ScreenFreeze, SnipFolder};
use kx_platform::absent::{NoFileAsk, NoFreeze, NoMediaOpen, NoRecorder, NoSnipFolder};
use std::sync::Arc;

/// The system's own maker of the Snips folder, for its owner alone.
#[cfg(unix)]
const MAKER: Guarded = kx_platform::owned::guarded;
/// The system's own maker of the Snips folder: protected, the user and the system alone.
#[cfg(windows)]
const MAKER: Guarded = crate::snip::guarded;

/// Snip's absent ports.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoKit;

impl Kit for NoKit {
    fn freeze(&self) -> Arc<dyn ScreenFreeze> {
        Arc::new(NoFreeze)
    }

    fn folder(&self, _: bool) -> Arc<dyn SnipFolder> {
        Arc::new(NoSnipFolder)
    }

    fn recorder(&self, _: MicSeal, _: Arc<dyn SnipFolder>) -> Arc<dyn Recorder> {
        Arc::new(NoRecorder)
    }

    fn dialogs(&self, _: Arc<dyn SnipFolder>) -> Arc<dyn FileAsk> {
        Arc::new(NoFileAsk)
    }

    fn player(&self, _: Arc<dyn SnipFolder>) -> Arc<dyn MediaOpen> {
        Arc::new(NoMediaOpen)
    }

    fn guarded(&self) -> Guarded {
        MAKER
    }
}
