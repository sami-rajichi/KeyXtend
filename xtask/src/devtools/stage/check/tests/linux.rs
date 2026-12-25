//! The Linux stage: an ELF file finds Qt's libraries through its own RUNPATH, else its RPATH, and any other library
//! through the system table, by exact name; a search folder outside its own in the stage is refused, the network rule
//! takes QML plugins by name, neither the worker nor the packs ship by default, and a speaking worker finds its engine
//! beside it in `bin`.

mod base;
mod xcb;

use super::*;
use crate::test_support::{linux_config, linux_speaking};
use kx_module_api::ports::PACK_DIR;

/// The program's place in the Linux test stage.
fn program() -> String {
    format!("bin/{}", linux_config().program())
}

/// What a file asks its loader for: `needed`, with `runpath` and `rpath` as `:`-separated lists, empty for none.
fn asks(needed: &[&str], runpath: &str, rpath: &str) -> Links {
    let list = |l: &str| match l {
        "" => Vec::new(),
        _ => l.split(':').map(String::from).collect(),
    };
    Links {
        needed: needed.iter().map(ToString::to_string).collect(),
        runpath: list(runpath),
        rpath: list(rpath),
        versions: Vec::new(),
    }
}

/// A fake Linux stage: each file is empty, and what it asks for is given by its stage path.
struct Elfs {
    dir: TempDir,
    links: BTreeMap<String, Links>,
}

/// A stage in Qt's layout that passes the Linux test table: each path with what it asks for.
fn passing() -> Vec<(String, Links)> {
    vec![
        (
            program(),
            asks(&["libQt6Qml.so.6", "libc.so.6"], "$ORIGIN/../lib", ""),
        ),
        (
            "lib/libQt6Core.so.6".into(),
            asks(&["libicudata.so.73", "libstdc++.so.6"], "$ORIGIN", ""),
        ),
        ("lib/libicudata.so.73".into(), asks(&[], "$ORIGIN", "")),
        (
            "lib/libQt6Qml.so.6".into(),
            asks(&["libQt6Network.so.6", "libQt6Core.so.6"], "$ORIGIN", ""),
        ),
        (
            "lib/libQt6Network.so.6".into(),
            asks(&["libQt6Core.so.6"], "$ORIGIN", ""),
        ),
        (
            "plugins/platforms/libqxcb.so".into(),
            asks(&["libQt6Core.so.6"], "$ORIGIN/../../lib", ""),
        ),
        ("qml/QtQuick/qmldir".into(), Links::default()),
        (
            "qml/QtQuick/libqtquick2plugin.so".into(),
            asks(
                &["libQt6Qml.so.6", "libQt6Network.so.6"],
                "${ORIGIN}/../../lib",
                "",
            ),
        ),
    ]
}

impl Elfs {
    /// The passing stage with `changes` on top: each path with what it asks for.
    fn new(changes: &[(&str, Links)]) -> Self {
        let mut files = passing();
        files.extend(changes.iter().map(|(p, l)| ((*p).to_string(), l.clone())));
        let dir = TempDir::new("stage-linux");
        let mut links = BTreeMap::new();
        for (file, asked) in files {
            let path = paths::join_rel(dir.path().to_path_buf(), &file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"").unwrap();
            links.insert(path_key(Path::new(&file)), asked);
        }
        Self { dir, links }
    }

    /// The stage check over this folder, with `config`.
    fn check_with(&self, config: &StageConfig) -> Result<Summary, DevError> {
        let read = |p: &Path| {
            let rel = p.strip_prefix(self.dir.path()).unwrap();
            Ok(self.links.get(&path_key(rel)).cloned().unwrap_or_default())
        };
        check_links(self.dir.path(), config, level(), read, |_| false)
    }

    /// The stage check over this folder, with the Linux test settings.
    fn check(&self) -> Result<Summary, DevError> {
        self.check_with(&linux_config())
    }
}

#[test]
fn a_stage_in_qts_layout_passes_through_each_files_own_runpath() {
    assert_eq!(Elfs::new(&[]).check().map(|s| s.files), Ok(8));
}

#[test]
fn a_search_folder_outside_the_files_own_in_the_stage_is_refused() {
    let qxcb = "plugins/platforms/libqxcb.so";
    for path in [
        "/home/me/Qt/6.11.2/gcc_64/lib",
        "lib",
        "",
        "$ORIGIN/../../../..",
        "$ORIGINAL",
    ] {
        let stage = Elfs::new(&[(
            qxcb,
            asks(
                &["libQt6Core.so.6"],
                &format!("$ORIGIN/../../lib:{path}"),
                "",
            ),
        )]);
        let err = StageError::RunPath {
            by: shown(qxcb),
            path: path.to_string(),
        };
        assert_eq!(refusal(stage.check()), Some(err), "{path}");
    }
    let unused_rpath = asks(&["libQt6Core.so.6"], "$ORIGIN/../../lib", "/opt/qt/lib");
    let stage = Elfs::new(&[(qxcb, unused_rpath)]);
    assert!(matches!(
        refusal(stage.check()),
        Some(StageError::RunPath { .. })
    ));
}

#[test]
fn a_library_the_runpath_misses_is_refused() {
    let qxcb = "plugins/platforms/libqxcb.so";
    let stage = Elfs::new(&[(qxcb, asks(&["libQt6Core.so.6"], "$ORIGIN", ""))]);
    let err = StageError::Unresolved {
        by: shown(qxcb),
        lib: "libQt6Core.so.6".to_string(),
    };
    assert_eq!(refusal(stage.check()), Some(err));
}

#[test]
fn the_rpath_counts_only_without_a_runpath() {
    let (needs, exe) = (["libQt6Qml.so.6", "libc.so.6"], program());
    let alone = Elfs::new(&[(exe.as_str(), asks(&needs, "", "$ORIGIN/../lib"))]);
    assert!(alone.check().is_ok());
    let shadowed = Elfs::new(&[(exe.as_str(), asks(&needs, "$ORIGIN", "$ORIGIN/../lib"))]);
    assert!(matches!(
        refusal(shadowed.check()),
        Some(StageError::Unresolved { .. })
    ));
}

#[test]
fn a_system_library_off_the_table_is_refused() {
    let exe = program();
    let stage = Elfs::new(&[(
        exe.as_str(),
        asks(&["libdbus-1.so.3"], "$ORIGIN/../lib", ""),
    )]);
    let err = StageError::Unresolved {
        by: shown(&exe),
        lib: "libdbus-1.so.3".to_string(),
    };
    assert_eq!(refusal(stage.check()), Some(err));
}

#[test]
fn the_loader_takes_a_library_name_only_in_its_own_letter_case() {
    let exe = program();
    for lib in ["libqt6qml.so.6", "LIBC.so.6"] {
        let needs = ["libQt6Qml.so.6", "libc.so.6", lib];
        let stage = Elfs::new(&[(exe.as_str(), asks(&needs, "$ORIGIN/../lib", ""))]);
        let err = StageError::Unresolved {
            by: shown(&exe),
            lib: lib.to_string(),
        };
        assert_eq!(refusal(stage.check()), Some(err), "{lib}");
    }
}

#[test]
fn a_search_folder_names_the_stage_folder_in_its_own_letter_case() {
    let exe = program();
    let needs = ["libQt6Qml.so.6", "libc.so.6"];
    let stage = Elfs::new(&[(exe.as_str(), asks(&needs, "$ORIGIN/../LIB", ""))]);
    let err = StageError::Unresolved {
        by: shown(&exe),
        lib: "libQt6Qml.so.6".to_string(),
    };
    assert_eq!(refusal(stage.check()), Some(err));
}

#[test]
fn a_qml_plugin_imports_the_network_library_only_when_the_rule_names_it() {
    let mut config = linux_config();
    config
        .linux
        .network
        .by
        .retain(|b| b != "libqtquick2plugin.so");
    let err = StageError::NetworkImport {
        by: shown("qml/QtQuick/libqtquick2plugin.so"),
        lib: "libQt6Network.so.6".to_string(),
    };
    assert_eq!(refusal(Elfs::new(&[]).check_with(&config)), Some(err));
}

#[test]
fn a_library_nothing_needs_is_refused() {
    let core = asks(&["libstdc++.so.6"], "$ORIGIN", "");
    let stage = Elfs::new(&[("lib/libQt6Core.so.6", core)]);
    let unused = StageError::Unused(shown("lib/libicudata.so.73"));
    assert_eq!(refusal(stage.check()), Some(unused));
}

#[test]
fn the_program_sits_in_bin_and_neither_the_worker_nor_the_packs_ship() {
    let config = linux_config();
    let worker = format!("bin/{}", config.worker_program());
    let pack = format!("{PACK_DIR}/en.kxw");
    for extra in [worker, pack, config.program()] {
        let stage = Elfs::new(&[(extra.as_str(), Links::default())]);
        assert_eq!(
            refusal(stage.check()),
            Some(StageError::Unplanned(shown(&extra)))
        );
    }
    let moved = Elfs::new(&[]);
    std::fs::remove_file(paths::join_rel(moved.dir.path().to_path_buf(), &program())).unwrap();
    assert!(matches!(refusal(moved.check()), Some(StageError::NoExe(_))));
}

#[test]
fn a_speaking_worker_finds_its_engine_beside_it_and_each_part_is_walked() {
    let config = linux_speaking();
    let worker = format!("bin/{}", config.worker_program());
    let engine = |worker_runpath: &str, floor_needs: &'static str| {
        Elfs::new(&[
            (
                worker.as_str(),
                asks(&["libtranscribe.so.0.6", "libc.so.6"], worker_runpath, ""),
            ),
            (
                "bin/libtranscribe.so.0.6",
                asks(&["libggml.so.1", "libstdc++.so.6"], "$ORIGIN", ""),
            ),
            ("bin/libggml.so.1", asks(&["libc.so.6"], "$ORIGIN", "")),
            (
                "bin/libggml-cpu-x64.so",
                asks(&[floor_needs], "$ORIGIN", ""),
            ),
        ])
    };
    assert!(
        engine("$ORIGIN", "libggml.so.1")
            .check_with(&config)
            .is_ok()
    );
    let lost = engine("", "libggml.so.1").check_with(&config);
    let (by, lib) = (shown(&worker), "libtranscribe.so.0.6".to_string());
    assert_eq!(refusal(lost), Some(StageError::Unresolved { by, lib }));
    let floor = engine("$ORIGIN", "libggml-base.so.1").check_with(&config);
    let (by, lib) = (
        shown("bin/libggml-cpu-x64.so"),
        "libggml-base.so.1".to_string(),
    );
    assert_eq!(refusal(floor), Some(StageError::Unresolved { by, lib }));
}
