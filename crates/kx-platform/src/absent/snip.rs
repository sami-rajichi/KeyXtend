//! Snip's freeze, folder, recorder, dialogs and player, where the system has none yet: Snip then offers no Video and
//! no Save, as in a hidden run.

use super::NOT_BUILT;
use kx_module_api::ports::{
    AskError, FileAsk, FolderPath, FreezeError, Frozen, Gear, MediaOpen, PickLimits, PlayError,
    RecordAsk, RecordError, RecordFacts, RecordNote, RecordRun, Recorder, SaveError, SaveTo,
    ScreenFreeze, ShotCap, SnipFile, SnipFolder, SpeedAsk, UnsavedFile,
};

/// No screen can be grabbed.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFreeze;

impl ScreenFreeze for NoFreeze {
    fn freeze(&self, _: ShotCap) -> Result<Frozen, FreezeError> {
        Err(FreezeError::Refused(NOT_BUILT))
    }
}

/// No Snips folder, as a hidden run has.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSnipFolder;

impl SnipFolder for NoSnipFolder {
    fn snips(&self) -> Option<FolderPath> {
        None
    }

    fn unsaved(&self) -> Result<Vec<UnsavedFile>, SaveError> {
        Err(SaveError::NoFolder)
    }

    fn mark_copied(&self, _: &SnipFile) -> Result<(), SaveError> {
        Err(SaveError::NoFolder)
    }

    fn prune_marks(&self) -> Result<(), SaveError> {
        Err(SaveError::NoFolder)
    }

    fn remove(&self, _: &SnipFile) -> Result<(), SaveError> {
        Err(SaveError::NoFolder)
    }

    fn free(&self) -> Result<u64, SaveError> {
        Err(SaveError::NoFolder)
    }
}

/// No video encoder and no sound device, so both video keys dim.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoRecorder;

impl Recorder for NoRecorder {
    fn facts(&self) -> RecordFacts {
        RecordFacts {
            video: false,
            mic: Gear::Missing,
            sound: Gear::Missing,
        }
    }

    fn start(
        &self,
        _: RecordAsk,
        _: Box<dyn Fn(RecordNote) + Send>,
    ) -> Result<Box<dyn RecordRun>, RecordError> {
        Err(RecordError::NoVideo)
    }

    fn speed(&self, _: &SpeedAsk) -> Result<SnipFile, RecordError> {
        Err(RecordError::NoVideo)
    }
}

/// No Save or folder dialog shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFileAsk;

impl FileAsk for NoFileAsk {
    fn save(&self, _: &SnipFile, _: &PickLimits) -> Result<Option<Box<dyn SaveTo>>, AskError> {
        Err(AskError::Failed)
    }

    fn folder(&self, _: &FolderPath, _: &PickLimits) -> Result<Option<FolderPath>, AskError> {
        Err(AskError::Failed)
    }
}

/// No player opens a video.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoMediaOpen;

impl MediaOpen for NoMediaOpen {
    fn play(&self, _: &SnipFile) -> Result<(), PlayError> {
        Err(PlayError::Refused(NOT_BUILT))
    }
}
