//! Settings' Open my settings folder over the whole app (P13): the ui module takes the platform's folder reveal, and
//! the boot hands it the data folder, which holds the settings file; a hidden run keeps no folder, so it has no row.

use crate::rig::{APP, Rig, WAIT};
use keyxtend::boot::Boot;
use keyxtend::hidden::Run;
use kx_module_api::Redacted;
use kx_module_api::ports::FolderPath;
use kx_platform::PORTABLE_DIR;
use kx_ui::settings_acts::{PRESS, SECTION};
use serde_json::Value;

/// The settings page's owner and row for the button, as the kernel's page file names them.
const OWNER: &str = "kernel";
const ROW: &str = "settings_folder";
/// The section that holds it.
const SYSTEM: &str = "system";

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

/// The keys of the rows Features and system shows in `boot`.
fn system_rows(boot: &Boot) -> Vec<String> {
    boot.hub.settings_open();
    assert!(boot.hub.settings_act(SECTION, "", SYSTEM, 0));
    let view: Value = serde_json::from_str(&boot.hub.settings_view()).unwrap();
    let rows = view["rows"].as_array().unwrap().iter();
    rows.map(|r| r["key"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_hidden_run_has_no_settings_folder_so_no_row_for_it() {
    let rig = Rig::new();
    let run = Run::Hidden {
        app: Redacted::new(APP.into()),
        off: Vec::new(),
    };
    let mut boot = rig.load_as(&run);
    boot.start().unwrap();
    assert!(!system_rows(&boot).iter().any(|k| k == ROW), "no row");
    assert!(!boot.hub.settings_act(PRESS, OWNER, ROW, 0));
    assert_eq!(rig.folders.shown(), []);
    let mut normal = Rig::new().load();
    normal.start().unwrap();
    assert!(
        system_rows(&normal).iter().any(|k| k == ROW),
        "a normal run has it"
    );
}
