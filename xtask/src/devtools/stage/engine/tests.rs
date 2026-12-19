//! The engine's settings stay plain and complete for their system, its parts go from the release folder to beside the
//! worker, and a stage without the processor part every machine runs is refused.

use super::*;
use crate::devtools::stage::planned;
use crate::test_support::{TempDir, linux_speaking, stage_config};
use kx_platform::speech::{DETECTOR, VOICE_FILES};

/// The test Windows engine.
fn windows() -> Engine {
    stage_config().windows.engine.unwrap()
}

/// The error `validate` gives after `change` is applied to the test Windows engine.
fn invalid(change: impl FnOnce(&mut Engine)) -> Result<(), ConfigError> {
    let mut engine = windows();
    change(&mut engine);
    engine.validate(Format::Pe)
}

#[test]
fn the_test_engines_pass_for_their_own_system_only() {
    assert_eq!(windows().validate(Format::Pe), Ok(()));
    let linux = linux_speaking().linux.engine.unwrap();
    assert_eq!(linux.validate(Format::Elf), Ok(()), "no card, no driver");
    let not_so = Err(ConfigError::NotType("linked", Format::Elf.ext()));
    assert_eq!(windows().validate(Format::Elf), not_so);
}

#[test]
fn parts_are_plain_library_names_in_lists_that_hold_some() {
    assert_eq!(
        invalid(|e| e.linked.clear()),
        Err(ConfigError::EmptyList("linked"))
    );
    assert_eq!(
        invalid(|e| e.loaded.clear()),
        Err(ConfigError::EmptyList("loaded"))
    );
    let bad = |n: &str| vec![n.to_string()];
    assert_eq!(
        invalid(|e| e.linked = bad("x/ggml.dll")),
        Err(ConfigError::NotPlain("linked"))
    );
    let not_lib = Err(ConfigError::NotType("loaded", Format::Pe.ext()));
    assert_eq!(invalid(|e| e.loaded.push("ggml.exe".to_string())), not_lib);
}

#[test]
fn the_floor_is_one_of_the_loaded_parts() {
    let unlisted = Err(ConfigError::NotListed("floor", "loaded"));
    assert_eq!(
        invalid(|e| e.floor = "ggml-cpu-avx.dll".to_string()),
        unlisted
    );
    assert_eq!(
        invalid(|e| e.floor = "transcribe.dll".to_string()),
        unlisted
    );
}

#[test]
fn the_driver_is_a_plain_name_only_staged_parts_may_import() {
    let driver = |change: fn(&mut Driver)| invalid(|e| change(e.driver.as_mut().unwrap()));
    assert_eq!(
        driver(|d| d.lib = "../vulkan-1.dll".to_string()),
        Err(ConfigError::NotPlain("driver"))
    );
    assert_eq!(
        driver(|d| d.by.clear()),
        Err(ConfigError::EmptyList("driver"))
    );
    let stranger = driver(|d| d.by.push("Qt6Gui.dll".to_string()));
    assert_eq!(stranger, Err(ConfigError::NotListed("driver", "engine")));
}

#[test]
fn every_part_goes_from_the_release_folder_to_beside_the_worker() {
    let release = Path::new("rel");
    let copies = |names: &[&str], bin: &Path| -> Vec<Copy> {
        let copy = |name: &&str| Copy {
            from: release.join(name),
            to: bin.join(name),
        };
        names.iter().map(copy).collect()
    };
    let parts = [
        "transcribe.dll",
        "ggml.dll",
        "ggml-cpu-x64.dll",
        "ggml-vulkan.dll",
    ];
    assert_eq!(
        plan(&windows(), release, Path::new("")),
        copies(&parts, Path::new(""))
    );
    let linux = linux_speaking().linux.engine.unwrap();
    let parts = ["libtranscribe.so.0.6", "libggml.so.1", "libggml-cpu-x64.so"];
    let bin = Path::new("bin");
    assert_eq!(plan(&linux, release, bin), copies(&parts, bin));
}

#[test]
fn a_stage_without_the_floor_part_is_refused() {
    let (dir, engine) = (TempDir::new("engine-floor"), windows());
    let want = Err(DevError::Stage(StageError::NoFloor(engine.floor.clone())));
    assert_eq!(check(dir.path(), &engine), want);
    std::fs::write(dir.path().join(&engine.floor), b"").unwrap();
    assert_eq!(check(dir.path(), &engine), Ok(()));
}

#[test]
fn only_the_card_part_beside_the_worker_may_import_the_driver() {
    let driver = windows().driver.unwrap();
    let imports = ["KERNEL32.dll".to_string(), "VULKAN-1.DLL".to_string()];
    let by = |file: &str, bin: &str| guard(Path::new(file), &imports, &driver, Path::new(bin));
    assert_eq!(by("ggml-vulkan.dll", ""), Ok(()));
    assert_eq!(by("bin/ggml-vulkan.dll", "bin"), Ok(()));
    let refused = [
        ("ggml-base.dll", ""),
        ("keyxtend-worker.exe", ""),
        ("voice/ggml-vulkan.dll", ""),
        ("ggml-vulkan.dll", "bin"),
    ];
    for (file, bin) in refused {
        let lib = imports[1].clone();
        let want = Err(DevError::Stage(StageError::DriverImport {
            by: paths::text(Path::new(file)),
            lib,
        }));
        assert_eq!(by(file, bin), want, "{file} with the worker in {bin:?}");
    }
}

#[test]
fn the_stage_list_holds_every_part_and_the_voice_files_beside_the_worker() {
    let cases = [
        (
            stage_config(),
            "",
            vec!["transcribe.dll", "ggml-vulkan.dll"],
        ),
        (
            linux_speaking(),
            "bin",
            vec!["libtranscribe.so.0.6", "libggml-cpu-x64.so"],
        ),
    ];
    for (config, bin, parts) in cases {
        let (listed, bin) = (planned(&config).unwrap(), Path::new(bin));
        assert!(
            parts.iter().all(|p| listed.contains(&bin.join(p))),
            "{listed:?}"
        );
        let voice = bin.join(VOICE_FILES).join(DETECTOR);
        assert!(listed.contains(&voice), "{listed:?}");
    }
}

#[test]
fn the_projects_stage_settings_pass_with_an_engine_for_each_system() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let text = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let manifest: toml::Table = text.parse().unwrap();
    let stage = manifest["workspace"]["metadata"]["stage"].clone();
    let config: crate::devtools::stage::StageConfig = stage.try_into().unwrap();
    assert_eq!(config.validate(), Ok(()));
    let engines = [&config.windows, &config.linux].map(|os| os.engine.as_ref());
    assert!(engines.iter().all(Option::is_some), "{engines:?}");
}
