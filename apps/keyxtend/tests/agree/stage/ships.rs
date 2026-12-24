//! Each stage table ships the worker and the word packs exactly where its system's ships table offers a module that
//! uses them, so the stage never decides what a platform offers (P15).

use super::stage;
use crate::fakes::{ports, tray};
use keyxtend::boot::modules;
use keyxtend::hidden::Run;
use kx_module_api::ports::{
    BoxesKey, CloudSpeechKey, ModelFilesKey, NewsKey, PicturesKey, SpeechKey, WordPacksKey,
};
use kx_module_api::{HostOs, ServiceId, ServiceKey};
use kx_platform::ships::Ships;
use kx_ui::Hub;

/// Each stage table's name with its system's ships table.
const SHIPS: [(&str, &str); 2] = [
    (
        "windows",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/kx-platform-windows/src/ships.toml"
        )),
    ),
    (
        "linux",
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/kx-platform-linux/src/ships.toml"
        )),
    ),
];

/// The ports the app serves in the worker (`boot::Services`) with no speech engine: pictures, backup boxes and
/// the new-version look.
const PLAIN_PORTS: [ServiceId; 3] = [PicturesKey::ID, BoxesKey::ID, NewsKey::ID];
/// The worker's ports that need its speech engine or come with it.
const SPEECH_PORTS: [ServiceId; 3] = [SpeechKey::ID, CloudSpeechKey::ID, ModelFilesKey::ID];

/// True if a module this build picks from `ships` requires one of `wanted`.
fn uses(ships: &Ships, wanted: &[ServiceId]) -> bool {
    let (hub, _requests) = Hub::new(ports(tray()), HostOs::Windows).unwrap();
    let picked = modules(&hub, &Run::Normal, ships);
    let requires = |m: &dyn kx_module_api::Module| m.manifest().requires;
    picked
        .iter()
        .any(|m| requires(m.as_ref()).iter().any(|r| wanted.contains(r)))
}

#[test]
fn each_stage_table_ships_the_worker_and_the_packs_where_its_system_offers_their_modules() {
    let stage = stage();
    for (system, table) in SHIPS {
        let (ships, os) = (Ships::parse(table).unwrap(), &stage[system]);
        let worker = if uses(&ships, &SPEECH_PORTS) {
            "engine"
        } else if uses(&ships, &PLAIN_PORTS) {
            "plain"
        } else {
            "none"
        };
        assert_eq!(os["worker"].as_str(), Some(worker), "{system} worker");
        let words = uses(&ships, &[WordPacksKey::ID]);
        assert_eq!(os["words"].as_bool(), Some(words), "{system} words");
    }
}
