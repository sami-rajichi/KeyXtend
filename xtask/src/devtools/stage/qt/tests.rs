use super::*;
use crate::test_support::{linux_config, stage_config};

/// The key Windows' table names for Qt's libraries.
const BINS: &str = "QT_INSTALL_BINS";

/// Qt's folders under the made-up install `root`, with its libraries in `libs`.
fn dirs(root: &std::path::Path, version: &str, libs: &str) -> QtDirs {
    QtDirs {
        version: version.to_string(),
        prefix: root.to_path_buf(),
        libs: root.join(libs),
        plugins: root.join("plugins"),
        qml: root.join("qml"),
    }
}

#[test]
fn parse_finds_the_prefix_and_the_folders() {
    let root = std::env::temp_dir().join("qt");
    let line = |key: &str, dir: &str| format!("{key}{SEP}{}", paths::text(&root.join(dir)));
    let text = [
        "QT_SYSROOT:".to_string(),
        format!("{VERSION}{SEP}6.11.2"),
        line(PREFIX, ""),
        line(BINS, "bin"),
        line(PLUGINS, "plugins"),
        line(QML, "qml"),
    ];
    let found = parse(&text.join("\n"), BINS).unwrap();
    assert_eq!(found, dirs(&root, "6.11.2", "bin"));
}

#[test]
fn only_the_reviewed_qt_is_staged() {
    let root = std::env::temp_dir().join("qt");
    let config = stage_config();
    let good = dirs(&root, "6.11.2", "bin");
    assert_eq!(reviewed(dirs(&root, "6.11.2", "bin"), &config), Ok(good));
    let err = StageError::QtVersion {
        found: "6.12.0".to_string(),
        want: "6.11.2".to_string(),
    };
    let newer = dirs(&root, "6.12.0", "bin");
    assert_eq!(reviewed(newer, &config), Err(err.into()));
}

#[test]
fn parse_names_a_missing_folder_or_version() {
    let prefix = paths::text(&std::env::temp_dir());
    let text = format!("{VERSION}{SEP}6.11.2\n{PREFIX}{SEP}{prefix}\n{BINS}{SEP}relative");
    let err = parse(&text, BINS).unwrap_err();
    assert!(err.to_string().contains(BINS), "{err}");
    let err = parse("", BINS).unwrap_err();
    assert!(err.to_string().contains(VERSION), "{err}");
}

#[test]
fn qmake_comes_only_from_an_absolute_variable() {
    let config = stage_config();
    let missing = DevError::MissingEnv("QMAKE".to_string());
    assert_eq!(qmake(&config, |_| None), Err(missing));
    assert!(qmake(&config, |_| Some("qmake.exe".to_string())).is_err());
    let exe = std::env::temp_dir().join("qmake.exe");
    assert_eq!(qmake(&config, |_| Some(paths::text(&exe))), Ok(exe));
}

#[test]
fn a_mirrored_stage_puts_each_qt_folder_where_qt_has_it() {
    let root = std::env::temp_dir().join("qt");
    let config = linux_config();
    let os = &config.linux;
    let own = dirs(&root, "6.11.2", "lib");
    assert_eq!(mirrored(&own, os, &config.qml_dir), Ok(()));
    let moved = QtDirs {
        plugins: root.join("lib").join("plugins"),
        ..dirs(&root, "6.11.2", "lib")
    };
    let ours = os.layout.as_ref().unwrap().plugins.clone();
    let qt = paths::text(&moved.plugins);
    let err = StageError::NotMirrored { ours, qt };
    assert_eq!(mirrored(&moved, os, &config.qml_dir), Err(err.into()));
    let other_qml = mirrored(&own, os, "imports");
    assert!(matches!(
        other_qml,
        Err(DevError::Stage(StageError::NotMirrored { .. }))
    ));
}

#[test]
fn a_stage_beside_the_program_keeps_its_own_layout() {
    let root = std::env::temp_dir().join("qt");
    let config = stage_config();
    let qt = dirs(&root, "6.11.2", "bin");
    assert_eq!(mirrored(&qt, &config.windows, &config.qml_dir), Ok(()));
}
