//! The `ui` module: its manifest, and a start that hands its settings, the face and the settings desk to the hub.

use crate::settings::FakeDesk;
use crate::{FakeFace, Rig, provide};
use kx_module_api::Capability::{
    EditSettings, KeyboardUi, OpenFolder, ReadClipboard, ReadFocusedText, Selection, Snip, Vault,
    Voice,
};
use kx_module_api::ports::{
    FolderReveal, FolderRevealKey, KeyboardFaceKey, SettingsDesk, SettingsDeskKey,
};
use kx_module_api::{Module, ModuleCx, ModuleError, ServiceError, ServiceKey, SettingsError};
use kx_platform_fake::FakeFolderReveal;
use kx_test_support::host::FakeHost;
use kx_test_support::tempdir::TempDir;
use kx_ui::settings_acts::PRESS;
use kx_ui::{ID, MANIFEST, UiModule, Wake};
use std::sync::Arc;
use std::time::Duration;

#[test]
fn it_needs_the_face_reads_the_lane_clipboard_quick_fill_the_chips_voice_and_snip_and_owns_ui() {
    assert_eq!(ID.as_str(), "ui");
    assert_eq!(
        MANIFEST.requires,
        [
            KeyboardFaceKey::ID,
            SettingsDeskKey::ID,
            FolderRevealKey::ID
        ]
    );
    assert!(MANIFEST.provides.is_empty());
    assert_eq!(
        MANIFEST.capabilities,
        [
            KeyboardUi,
            ReadFocusedText,
            ReadClipboard,
            Vault,
            Selection,
            Voice,
            Snip,
            EditSettings,
            OpenFolder
        ]
    );
    assert_eq!(KeyboardFaceKey::CAPABILITY, Some(KeyboardUi));
    assert_eq!(FolderRevealKey::CAPABILITY, Some(OpenFolder));
    assert!(MANIFEST.settings.is_some_and(|s| s.version == 1));
}

#[test]
fn without_keyboard_ui_it_cannot_get_the_face() {
    let rig = Rig::new();
    let mut host = FakeHost::new(&MANIFEST);
    provide(&mut host, Arc::new(FakeFace::default()));
    host.granted.clear();
    let mut module = UiModule::new(Arc::clone(&rig.hub));
    let err = module.start(&mut ModuleCx::new(&mut host)).err();
    let refused = ServiceError::NotGranted(KeyboardFaceKey::ID, KeyboardUi);
    assert_eq!(err, Some(ModuleError::Service(refused)));
    assert_eq!(rig.hub.board_json(), "null", "nothing was attached");
}

#[test]
fn a_start_hands_the_settings_and_face_to_the_hub_and_a_stop_takes_the_face_back() {
    let rig = Rig::new();
    let mut host = FakeHost::new(&MANIFEST);
    host.put("tip_ms", 700.into());
    provide(&mut host, Arc::new(FakeFace::default()));
    let mut module = UiModule::new(Arc::clone(&rig.hub));
    assert!(module.start(&mut ModuleCx::new(&mut host)).is_ok());
    assert_eq!(rig.hub.settings().tip_ms, 700);
    assert_eq!(rig.hub.board_json(), r#"{"board":1}"#);
    assert_eq!(rig.wakes(), [Wake::Settings]);
    module.stop();
    assert_eq!(rig.hub.board_json(), "null");
    assert_eq!(rig.hub.settings().tip_ms, 700, "the last settings stay");
}

#[test]
fn bad_settings_or_no_face_fail_the_start() {
    let rig = Rig::new();
    let mut module = UiModule::new(Arc::clone(&rig.hub));
    let mut host = FakeHost::new(&MANIFEST);
    host.put("page_rows", 0.into());
    provide(&mut host, Arc::new(FakeFace::default()));
    let err = module.start(&mut ModuleCx::new(&mut host)).err();
    assert!(
        matches!(err, Some(ModuleError::Settings(SettingsError::Invalid(_)))),
        "{err:?}"
    );
    let mut bare = FakeHost::new(&MANIFEST);
    let err = module.start(&mut ModuleCx::new(&mut bare)).err();
    let missing = ServiceError::Missing(KeyboardFaceKey::ID);
    assert_eq!(err, Some(ModuleError::Service(missing)));
    assert_eq!(rig.hub.board_json(), "null", "nothing was attached");
}

#[test]
fn a_start_takes_the_settings_desk_and_runs_on_without_it() {
    let rig = Rig::new();
    let mut host = FakeHost::new(&MANIFEST);
    provide(&mut host, Arc::new(FakeFace::default()));
    let mut module = UiModule::new(Arc::clone(&rig.hub));
    assert!(
        module.start(&mut ModuleCx::new(&mut host)).is_ok(),
        "no desk"
    );
    assert_eq!(rig.hub.settings_view(), "null");
    let desk: Arc<dyn SettingsDesk> = Arc::new(FakeDesk::real(Arc::clone(&host.sink)));
    let stored = (SettingsDeskKey::CAPABILITY, Box::new(desk) as _);
    host.services.insert(SettingsDeskKey::ID, stored);
    host.granted.push(EditSettings);
    assert!(module.start(&mut ModuleCx::new(&mut host)).is_ok());
    assert_ne!(rig.hub.settings_view(), "null", "the desk was taken");
    module.stop();
    assert_eq!(rig.hub.settings_view(), "null", "a stop lets it go");
}

/// Open my settings folder shows the folder through the platform's reveal, which the start takes behind `OpenFolder`;
/// the keyboard runs without it, and a stop lets it go.
#[test]
fn a_start_takes_the_folder_reveal_and_runs_on_without_it() {
    let rig = Rig::new();
    let dir = TempDir::new("kx-ui-module-folder").unwrap();
    rig.hub.set_settings_folder(dir.path().to_path_buf());
    let mut host = FakeHost::new(&MANIFEST);
    provide(&mut host, Arc::new(FakeFace::default()));
    let desk: Arc<dyn SettingsDesk> = Arc::new(FakeDesk::real(Arc::clone(&host.sink)));
    let stored = (SettingsDeskKey::CAPABILITY, Box::new(desk) as _);
    host.services.insert(SettingsDeskKey::ID, stored);
    host.granted.push(EditSettings);
    let mut module = UiModule::new(Arc::clone(&rig.hub));
    let open = |rig: &Rig| rig.hub.settings_act(PRESS, "kernel", "settings_folder", 0);
    assert!(
        module.start(&mut ModuleCx::new(&mut host)).is_ok(),
        "no reveal"
    );
    assert!(!open(&rig), "nothing to show it with");
    let reveal = Arc::new(FakeFolderReveal::new());
    let shared: Arc<dyn FolderReveal> = reveal.clone();
    let stored = (FolderRevealKey::CAPABILITY, Box::new(shared) as _);
    host.services.insert(FolderRevealKey::ID, stored);
    host.granted.push(OpenFolder);
    assert!(module.start(&mut ModuleCx::new(&mut host)).is_ok());
    assert!(open(&rig));
    assert!(reveal.wait_shown(1, Duration::from_secs(10)));
    module.stop();
    assert!(!open(&rig), "a stop lets it go");
}
