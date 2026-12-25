//! What a copy that is filmed must not reach: the clipboard, and, should Dictation or Snip ever run in it, the
//! microphone, a model's file, a cloud service, the screens and the Snips folder. Its keyboard shows nothing of that.

use super::wakes;
use crate::rig::{Rig, WAIT, hear};
use keyxtend::boot::Boot;
use keyxtend::hidden::Run;
use keyxtend::posed::refusing;
use kx_module_api::ports::{
    ClipError, ClipPart, ClipWait, CloudFault, Drive, Gear, SHOT_CAP_MB, ShotCap, SnipAsk,
    SnipLine, VoiceAsk, VoiceLine,
};
use kx_module_api::{HostOs, Redacted};
use kx_platform_fake::cloud_suite::key_test;
use kx_test_support::paths::native_path;
use kx_ui::Hub;
use serde_json::Value;
use std::sync::mpsc::{Sender, channel};

/// The keys that the mouse helper and Power light once they run.
const LATE: [&str; 3] = ["rclick", "grab", "power"];

#[test]
fn no_microphone_model_service_screen_or_snips_folder_is_reached() {
    let rig = Rig::new();
    rig.files.set_drives(vec![Drive {
        root: Redacted::new(native_path(r"D:\")),
        name: Redacted::new("D:".into()),
        free: 1,
    }]);
    rig.speech.set_clips(&["en"]);
    let services = refusing(rig.services(&Run::Normal));
    assert!(services.speech.clips().is_empty(), "no voice worker");
    assert_eq!(services.cloud.test(key_test()), Err(CloudFault::Gone));
    assert!(services.models.drives().is_empty(), "no drive is looked at");
    let cap = ShotCap::new(*SHOT_CAP_MB.start()).unwrap();
    assert!(services.snip.freeze.freeze(cap).is_err());
    assert!(services.snip.folder.snips().is_none());
    let facts = services.snip.recorder.facts();
    assert_eq!((facts.video, facts.mic), (false, Gear::Missing));
}

#[test]
fn nothing_is_read_from_the_clipboard_and_nothing_is_written_to_it() {
    const SOON: ClipWait = ClipWait {
        open_ms: 1,
        poll_ms: 1,
    };
    let rig = Rig::new();
    rig.clip.set_text(Some("mine"));
    let services = refusing(rig.services(&Run::Normal));
    let (read, write) = (services.clipboard, services.writer);
    assert!(read.text(SOON, 9).is_ok_and(|t| t.is_none()));
    assert!(read.unmarked_text(SOON, 9).is_ok_and(|t| t.is_none()));
    let parts = [ClipPart::Text(Redacted::new("a".into()))];
    for wrote in [
        write.write(&parts, SOON),
        write.write_lent(&parts, SOON),
        write.write_kept(&parts, SOON),
    ] {
        assert_eq!(wrote, Err(ClipError::Refused));
    }
    assert!(rig.writer.writes().is_empty(), "no write came through");
}

/// A new copy whose Dictation and Snip run, and which tells `wake` of news for its UI; `shut` refuses what lies outside it.
fn started(shut: bool, wake: &Sender<()>) -> (Rig, Boot) {
    let rig = Rig::new();
    let run = Run::Normal;
    let mut services = rig.services(&run);
    if shut {
        services = refusing(services);
    }
    let mut boot = rig.load_with(&run, services, HostOs::Windows);
    wakes(&boot.hub, wake);
    boot.start().unwrap();
    let bus = boot.kernel.bus();
    let ((_voice, voice), (_snip, snip)) = (hear::<VoiceLine>(&bus), hear::<SnipLine>(&bus));
    bus.publish(&VoiceAsk).unwrap();
    bus.publish(&SnipAsk).unwrap();
    assert!(voice.recv_timeout(WAIT).is_ok(), "Dictation runs");
    assert!(snip.recv_timeout(WAIT).is_ok(), "Snip runs");
    (rig, boot)
}

/// What the keyboard of `hub` shows: its keys, its lane, its notices, and the windows of Dictation and Snip.
fn shown(hub: &Hub) -> [String; 5] {
    [
        hub.state_json(),
        hub.words_json(),
        format!("{:?}", hub.shown_notices()),
        hub.voice_json().to_string(),
        hub.snip_json().to_string(),
    ]
}

/// The keys of the other modules are lit in `state`, which each module does from its own thread once it runs.
fn lit(state: &str) -> bool {
    let state: Value = serde_json::from_str(state).unwrap();
    LATE.iter().all(|&id| state["keys"][id]["dim"] == false)
}

#[test]
fn the_keyboard_looks_as_one_that_may_reach_them() {
    let (wake, woken) = channel();
    let copies = [true, false].map(|shut| started(shut, &wake));
    loop {
        let [shut, open] = copies.each_ref().map(|(_, boot)| shown(&boot.hub));
        if shut == open && lit(&open[0]) {
            break;
        }
        if woken.recv_timeout(WAIT).is_err() {
            assert_eq!(shut, open, "the same with nothing new for {WAIT:?}");
            panic!("a key of {LATE:?} stays dim");
        }
    }
}
