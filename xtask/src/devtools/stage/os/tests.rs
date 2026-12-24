//! A system's table stays plain and complete for its format, a speaking worker has an engine of that format, and Qt's
//! files land where the table lays them out.

use super::*;
use crate::devtools::stage::StageError;
use crate::test_support::{linux_config, stage_config};

/// The error `validate` gives after `change` is applied to the test Linux table.
fn invalid(change: impl FnOnce(&mut OsStage)) -> Result<(), ConfigError> {
    let mut os = linux_config().linux;
    change(&mut os);
    os.validate()
}

#[test]
fn the_test_tables_pass_and_each_host_picks_its_own() {
    let (windows, linux) = (stage_config(), linux_config());
    assert_eq!(
        (windows.windows.validate(), linux.linux.validate()),
        (Ok(()), Ok(()))
    );
    assert_eq!(windows.os().map(|o| o.format), Ok(Format::Pe));
    assert_eq!(linux.os().map(|o| o.format), Ok(Format::Elf));
    let hosts = [
        (cfg!(windows), Host::Windows),
        (cfg!(target_os = "linux"), Host::Linux),
    ];
    let here = hosts.into_iter().find_map(|(on, host)| on.then_some(host));
    assert_eq!(Host::here(), here);
}

#[test]
fn a_system_without_a_table_is_refused() {
    let mut config = stage_config();
    config.host = None;
    assert_eq!(config.os().err(), Some(StageError::NoTable));
    let plan = crate::devtools::stage::plan(&config, &QtDirs::default(), Path::new(""));
    assert_eq!(plan.err(), Some(StageError::NoTable.into()));
    let text = StageError::NoTable.to_string();
    assert_eq!(text, "no stage table for this system");
}

#[test]
fn an_elf_table_holds_so_libraries_and_names_its_system_libraries_and_base() {
    let not_lib = Err(ConfigError::NotType("libs", elf::LIB_EXT));
    assert_eq!(invalid(|o| o.libs.push("Qt6Core.dll".to_string())), not_lib);
    let plugin = Err(ConfigError::NotType("plugins", elf::LIB_EXT));
    assert_eq!(
        invalid(|o| o.plugins = vec!["platforms/qxcb".to_string()]),
        plugin
    );
    let none = Err(ConfigError::EmptyList("system"));
    assert_eq!(invalid(|o| o.system.clear()), none);
    let unnamed = Err(ConfigError::EmptyValue("base"));
    assert_eq!(invalid(|o| o.base = None), unnamed);
}

#[test]
fn a_pe_table_names_its_system_folder() {
    let mut os = stage_config().windows;
    os.system_dir = None;
    assert_eq!(os.validate(), Err(ConfigError::NotRelative("system_dir")));
    let mut os = stage_config().windows;
    os.api_sets.clear();
    assert_eq!(os.validate(), Err(ConfigError::EmptyList("api_sets")));
}

#[test]
fn the_libraries_folder_key_must_be_named() {
    let unnamed = Err(ConfigError::EmptyValue("libs_from"));
    assert_eq!(invalid(|o| o.libs_from = " ".to_string()), unnamed);
}

#[test]
fn a_network_importer_is_a_listed_library_or_plugin_by_file_name() {
    let unlisted = Err(ConfigError::NotListed("network", "libs"));
    assert_eq!(
        invalid(|o| o.network.by.push("libqshapes.so".to_string())),
        unlisted
    );
    let path = Err(ConfigError::NotPlain("network"));
    let by = "QtQuick/libqtquick2plugin.so".to_string();
    assert_eq!(invalid(|o| o.network.by.push(by)), path);
}

#[test]
fn a_mirrored_layout_is_relative() {
    let bad = |o: &mut OsStage| o.layout.as_mut().unwrap().lib = "../lib".to_string();
    assert_eq!(invalid(bad), Err(ConfigError::NotRelative("layout")));
    assert_eq!(invalid(|o| o.worker = WorkerPart::Plain), Ok(()));
    assert_eq!(invalid(|o| o.words = true), Ok(()));
}

#[test]
fn a_speaking_worker_ships_an_engine_of_its_tables_format_with_the_layout() {
    assert_eq!(invalid(|o| o.worker = WorkerPart::Engine), Ok(()));
    let none = |o: &mut OsStage| {
        o.worker = WorkerPart::Engine;
        o.engine = None;
    };
    assert_eq!(invalid(none), Err(ConfigError::EmptyValue("engine")));
    let quiet = |o: &mut OsStage| o.engine = None;
    assert_eq!(invalid(quiet), Ok(()), "a quiet worker needs none");
    let dll = |o: &mut OsStage| {
        o.engine
            .as_mut()
            .unwrap()
            .loaded
            .push("ggml.dll".to_string());
    };
    let not_so = Err(ConfigError::NotType("loaded", Format::Elf.ext()));
    assert_eq!(invalid(dll), not_so, "checked even while unused");
}

#[test]
fn the_engine_speaks_only_while_the_worker_ships_with_it() {
    let mut os = linux_config().linux;
    assert_eq!(os.speaking(), None, "a worker that does not ship");
    os.worker = WorkerPart::Plain;
    assert_eq!(os.speaking(), None, "a plain worker");
    os.worker = WorkerPart::Engine;
    assert_eq!(os.speaking(), os.engine.as_ref());
}

#[test]
fn qt_files_go_where_the_layout_puts_them() {
    let root = std::env::temp_dir().join("qt");
    let qt = QtDirs {
        libs: root.join("lib"),
        plugins: root.join("plugins"),
        qml: root.join("qml"),
        ..QtDirs::default()
    };
    let config = linux_config();
    let copies = config.linux.qt_files(&qt, &config.qml_dir);
    let rel = |p: &str| paths::join_rel(PathBuf::new(), p);
    let pair = |from: PathBuf, to: &str| Copy { from, to: rel(to) };
    let want = [
        pair(qt.libs.join("libQt6Core.so.6"), "lib/libQt6Core.so.6"),
        pair(
            paths::join_rel(qt.plugins.clone(), "platforms/libqxcb.so"),
            "plugins/platforms/libqxcb.so",
        ),
        pair(
            paths::join_rel(qt.qml.clone(), "QtQuick/libqtquick2plugin.so"),
            "qml/QtQuick/libqtquick2plugin.so",
        ),
    ];
    for copy in &want {
        assert!(copies.contains(copy), "{copy:?}");
    }
    assert_eq!(
        (config.linux.bin(), config.linux.lib_dir()),
        (rel("bin"), rel("lib"))
    );
    assert_eq!(stage_config().windows.bin(), PathBuf::new());
}

#[test]
fn the_importers_are_the_staged_paths_of_the_named_files_by_the_formats_key() {
    let config = linux_config();
    let importers = config.linux.importers(&config.qml_dir);
    let want = ["lib/libQt6Qml.so.6", "qml/QtQuick/libqtquick2plugin.so"];
    assert_eq!(importers, want.map(String::from).into_iter().collect());
    let windows = stage_config();
    let importers = windows.windows.importers(&windows.qml_dir);
    assert!(importers.contains("qt6qml.dll"), "{importers:?}");
}

#[test]
fn the_linux_plan_puts_the_program_in_bin_and_ships_no_worker_engine_or_voice() {
    let (qt, config) = (QtDirs::default(), linux_config());
    let release = std::env::temp_dir().join("out");
    let copies = crate::devtools::stage::plan(&config, &qt, &release).unwrap();
    let program = Copy {
        from: release.join(config.program()),
        to: Path::new("bin").join(config.program()),
    };
    assert_eq!(copies.first(), Some(&program));
    let mut listed = crate::devtools::stage::planned(&config).unwrap();
    listed.retain(|p| !p.starts_with("bin/licenses"));
    assert_eq!(listed.len(), copies.len(), "{listed:?}");
    assert!(!listed.iter().any(|p| p.ends_with(config.worker_program())));
}
