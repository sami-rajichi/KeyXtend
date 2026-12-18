//! The build's engine copy (ADR-0101): it finds the profile's folder in both of cargo's layouts, takes Linux libraries
//! by name, versioned ones too, and copies only those.

#[allow(
    dead_code,
    reason = "Only the build reads the folders' names and the RUNPATH."
)]
#[path = "../build/engine.rs"]
mod engine;

use std::path::{Path, PathBuf};

#[test]
fn libraries_are_known_by_name_with_or_without_a_version() {
    for name in [
        "libggml-cpu-x64.so",
        "libtranscribe.so.0.6",
        "libggml.so.1",
        "libggml-base.so.1.1.0",
    ] {
        assert!(engine::is_lib(name), "{name}");
    }
    for name in [
        ".so",
        "libggml.so.",
        "libggml.so.x",
        "transcribe-link.json",
        "ggml.dll",
        "libggml.sox",
    ] {
        assert!(!engine::is_lib(name), "{name}");
    }
}

#[test]
fn the_profile_folder_holds_the_build_folder_in_both_layouts() {
    let release = Path::new("target").join("release");
    let old = release
        .join("build")
        .join("keyxtend-worker-1a2b")
        .join("out");
    let new = release
        .join("build")
        .join("keyxtend-worker")
        .join("1a2b")
        .join("out");
    assert_eq!(engine::profile(&old), Some(release.clone()));
    assert_eq!(engine::profile(&new), Some(release));
    assert_eq!(engine::profile(Path::new("out")), None);
}

#[test]
fn only_the_libraries_are_copied() {
    let dir = std::env::temp_dir().join(format!("kx-build-engine-{}", std::process::id()));
    let (from, to) = (dir.join("from"), dir.join("to"));
    std::fs::create_dir_all(&from).unwrap();
    std::fs::create_dir_all(&to).unwrap();
    let names = [
        "libggml-cpu-x64.so",
        "libtranscribe.so.0.6",
        "transcribe-link.json",
    ];
    for name in names {
        std::fs::write(from.join(name), name).unwrap();
    }
    std::fs::create_dir_all(from.join("cmake.so")).unwrap();
    assert_eq!(engine::copy(&from, &to).unwrap(), 2);
    let mut copied: Vec<PathBuf> = std::fs::read_dir(&to)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    copied.sort();
    assert_eq!(copied, [to.join(names[0]), to.join(names[1])]);
    assert_eq!(std::fs::read_to_string(&copied[1]).unwrap(), names[1]);
    std::fs::remove_dir_all(dir).unwrap();
}
