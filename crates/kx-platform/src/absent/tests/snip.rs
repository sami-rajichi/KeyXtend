//! The absent freeze, Snips folder, recorder, dialogs and player.

use super::{deaf, folder};
use crate::absent::{NOT_BUILT, NoFileAsk, NoFreeze, NoMediaOpen, NoRecorder, NoSnipFolder};
use kx_module_api::ports::{
    AskError, FileAsk, FileKind, FolderPath, FreezeError, Gear, MediaOpen, Part, PickLimits,
    PlayError, RecordAsk, RecordError, RecordFacts, RecordWaits, Recorder, Rect, SHOT_CAP_MB,
    SaveError, ScreenFreeze, ShotCap, SnipFile, SnipFolder, Speed, SpeedAsk,
};

/// Waits no absent adapter reads.
const WAITS: RecordWaits = RecordWaits {
    start_ms: 0,
    tick_ms: 0,
    end_ms: 0,
    switch_ms: 0,
    speed_ms: 0,
    speed_mb_ms: 0,
};

/// A video in the test folder.
fn video() -> SnipFile {
    SnipFile::new(folder().join("a.mp4"), FileKind::Mp4).unwrap()
}

#[test]
fn no_screen_is_grabbed() {
    let cap = ShotCap::new(*SHOT_CAP_MB.start()).unwrap();
    assert_eq!(
        NoFreeze.freeze(cap).err(),
        Some(FreezeError::Refused(NOT_BUILT))
    );
}

#[test]
fn there_is_no_snips_folder_as_in_a_hidden_run() {
    let file = video();
    assert_eq!(NoSnipFolder.snips(), None);
    assert_eq!(NoSnipFolder.unsaved().err(), Some(SaveError::NoFolder));
    assert_eq!(NoSnipFolder.mark_copied(&file), Err(SaveError::NoFolder));
    assert_eq!(NoSnipFolder.prune_marks(), Err(SaveError::NoFolder));
    assert_eq!(NoSnipFolder.remove(&file), Err(SaveError::NoFolder));
    assert_eq!(NoSnipFolder.free(), Err(SaveError::NoFolder));
}

#[test]
fn nothing_records_so_both_video_keys_dim() {
    let missing = RecordFacts {
        video: false,
        mic: Gear::Missing,
        sound: Gear::Missing,
    };
    assert_eq!(NoRecorder.facts(), missing);
    let rect = Rect {
        x: 0,
        y: 0,
        w: 1,
        h: 1,
    };
    let ask = RecordAsk {
        part: Part::new(rect).unwrap(),
        fps: 0,
        mic: None,
        sound: false,
        max_min: 0,
        min_free_mb: 0,
        job_mb: 0,
        waits: WAITS,
    };
    assert_eq!(
        NoRecorder.start(ask, deaf()).err(),
        Some(RecordError::NoVideo)
    );
    let speed = SpeedAsk {
        from: video(),
        speed: Speed::PLAIN,
        min_free_mb: 0,
        job_mb: 0,
        waits: WAITS,
    };
    assert_eq!(NoRecorder.speed(&speed), Err(RecordError::NoVideo));
}

#[test]
fn no_dialog_shows_and_no_video_plays() {
    let limits = PickLimits {
        job_mb: 0,
        dialog_min: 0,
        idle_s: 0,
        restart_ms: 0,
        restart_max_ms: 0,
    };
    let here = FolderPath::new(folder()).unwrap();
    assert_eq!(
        NoFileAsk.save(&video(), &limits).err(),
        Some(AskError::Failed)
    );
    assert_eq!(NoFileAsk.folder(&here, &limits), Err(AskError::Failed));
    assert_eq!(
        NoMediaOpen.play(&video()),
        Err(PlayError::Refused(NOT_BUILT))
    );
}
