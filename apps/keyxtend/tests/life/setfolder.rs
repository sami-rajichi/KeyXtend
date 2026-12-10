//! Settings' Open my settings folder over the whole app (P13): the ui module takes the platform's folder reveal, and
//! the boot hands it the data folder, which holds the settings file; a hidden run keeps no folder to show.

use crate::rig::{APP, Rig, WAIT};
use keyxtend::hidden::Run;
use kx_module_api::Redacted;
use kx_module_api::ports::FolderPath;
use kx_platform::PORTABLE_DIR;
use kx_ui::settings_acts::PRESS;

/// The settings page's owner and row for the button, as the kernel's page file names them.
const OWNER: &str = "kernel";
const ROW: &str = "settings_folder";

#[test]
fn open_my_settings_folder_shows_the_data_folder() {
    let rig = Rig::new();
    let mut boot = rig.load();
    boot.start().unwrap();
    boot.hub.settings_open();
    assert!(boot.hub.settings_act(PRESS, OWNER, ROW, 0));
    assert!(rig.folders.wait_shown(1, WAIT));
    let data = FolderPath::new(rig.exe.path().join(PORTABLE_DIR)).unwrap();
    assert_eq!(rig.folders.shown(), [data]);
}

#[test]
fn a_hidden_run_has_no_settings_folder_to_show() {
    let rig = Rig::new();
    let run = Run::Hidden {
        app: Redacted::new(APP.into()),
        off: Vec::new(),
    };
    let mut boot = rig.load_as(&run);
    boot.start().unwrap();
    boot.hub.settings_open();
    assert!(!boot.hub.settings_act(PRESS, OWNER, ROW, 0));
    assert!(rig.folders.shown().is_empty());
}
