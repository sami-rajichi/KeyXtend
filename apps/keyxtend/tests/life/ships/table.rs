//! The system's ships table over the whole app (P15): the modules the app knows are its module features, a table
//! keeps only the modules it lists, and a module left out has its keys dimmed with its tip, doing nothing, as a build
//! without that module's feature draws them.

use super::{MODULE_FEATURE, features};
use crate::fakes::{ports, tray};
use crate::rig::Rig;
use keyxtend::boot::{Boot, modules};
use keyxtend::hidden::Run;
use kx_mod_keyboard::view::MOUSE_OFF_TIP;
use kx_module_api::ports::{FaceAction, KeyId};
use kx_module_api::{HostOs, Module, ModuleId};
use kx_platform::ships::{MODULES, Ships};
use serde_json::Value;

/// The core alone, as Linux and macOS offer it first.
const CORE: &str = r#"modules = ["layouts", "keyboard"]"#;
/// The mouse module's keys: Right-click and Grab.
const MOUSE_KEYS: [&str; 2] = ["grab", "rclick"];

/// The core table.
fn core() -> Ships {
    Ships::parse(CORE).unwrap()
}

/// The ids of `list`, in order.
fn ids(list: &[Box<dyn Module>]) -> Vec<ModuleId> {
    list.iter().map(|m| m.manifest().id).collect()
}

/// The app over the rig's fakes on Linux, offering the core alone.
fn core_boot(rig: &Rig) -> Boot {
    let run = Run::Normal;
    let (services, ui) = (rig.services(&run), ports(tray()));
    Boot::load(
        rig.platform(),
        services,
        ui,
        &run,
        HostOs::Linux,
        &core(),
        None,
    )
    .unwrap()
}

/// The keys `boot` draws dimmed with the mouse-off tip, by id, in order.
fn mouse_off(boot: &Boot) -> Vec<String> {
    let state: Value = serde_json::from_str(&boot.hub.state_json()).unwrap();
    let keys = state["keys"].as_object().unwrap();
    let off = |k: &Value| k["dim"] == true && k["tip"] == MOUSE_OFF_TIP;
    keys.iter()
        .filter(|(_, k)| off(k))
        .map(|(id, _)| id.clone())
        .collect()
}

#[test]
fn the_known_modules_are_the_apps_module_features_and_a_full_build_ships_each() {
    let features = features();
    let mut named: Vec<&str> = features
        .keys()
        .filter_map(|f| f.strip_prefix(MODULE_FEATURE))
        .collect();
    let mut known: Vec<&str> = MODULES.iter().map(|id| id.as_str()).collect();
    named.sort_unstable();
    known.sort_unstable();
    assert_eq!(known, named);
    assert_eq!(ids(&Rig::shipped()), crate::shipped_ids());
}

#[test]
fn the_core_table_keeps_only_the_core_and_the_ui() {
    let hub = Rig::new().load().hub;
    let shipped = ids(&modules(&hub, &Run::Normal, &core()));
    assert_eq!(
        shipped,
        [kx_mod_layouts::ID, kx_mod_keyboard::ID, kx_ui::ID]
    );
}

#[test]
fn a_boot_without_the_mouse_module_dims_its_keys_and_they_do_nothing() {
    let rig = Rig::new();
    let mut boot = core_boot(&rig);
    boot.start().unwrap();
    assert_eq!(boot.kernel.state(kx_mod_mouse::ID), None, "never added");
    assert_eq!(mouse_off(&boot), MOUSE_KEYS);
    for id in MOUSE_KEYS {
        let _ = boot.hub.act(FaceAction::Tap {
            id: KeyId::new(id),
            back: false,
        });
    }
    assert_eq!(mouse_off(&boot), MOUSE_KEYS, "still off");
    assert!(rig.injector.strokes().is_empty(), "nothing went out");
}
