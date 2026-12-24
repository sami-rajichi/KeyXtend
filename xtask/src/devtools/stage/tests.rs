use super::*;
use crate::config::ConfigError;
use crate::test_support::{stage_config as config, stage_json};
mod fill;
mod fresh;

/// The error `validate` gives after `change` is applied to the test settings.
fn invalid(change: impl FnOnce(&mut StageConfig)) -> Result<(), ConfigError> {
    let mut c = config();
    change(&mut c);
    c.validate()
}

/// Qt's folders under one made-up install.
fn qt() -> QtDirs {
    let root = std::env::temp_dir().join("qt");
    QtDirs {
        version: "6.11.2".to_string(),
        prefix: root.clone(),
        libs: root.join("bin"),
        plugins: root.join("plugins"),
        qml: root.join("qml"),
    }
}

#[test]
fn test_settings_pass_validation() {
    assert_eq!(config().validate(), Ok(()));
}

#[test]
fn the_cap_must_not_be_zero() {
    assert_eq!(
        invalid(|c| c.max_mb = 0),
        Err(ConfigError::ZeroValue("max_mb"))
    );
}

#[test]
fn names_must_be_plain() {
    assert_eq!(
        invalid(|c| c.app = "../x".to_string()),
        Err(ConfigError::NotPlain("app"))
    );
    assert_eq!(
        invalid(|c| c.worker = "bin/w".to_string()),
        Err(ConfigError::NotPlain("worker"))
    );
    assert_eq!(
        invalid(|c| c.windows.libs = vec!["bin/Qt6Core.dll".to_string()]),
        Err(ConfigError::NotPlain("libs"))
    );
    assert_eq!(
        invalid(|c| c.banned = vec!["a/b".to_string()]),
        Err(ConfigError::NotPlain("banned"))
    );
}

#[test]
fn folders_must_be_relative_and_plain() {
    assert_eq!(
        invalid(|c| c.out_dir = "../out".to_string()),
        Err(ConfigError::NotRelative("out_dir"))
    );
    assert_eq!(
        invalid(|c| c.windows.plugins = vec!["../platforms/q.dll".to_string()]),
        Err(ConfigError::NotRelative("plugins"))
    );
    assert_eq!(
        invalid(|c| c.windows.qml = vec!["C:/qml/qmldir".to_string()]),
        Err(ConfigError::NotRelative("qml"))
    );
}

#[test]
fn required_lists_must_not_be_empty() {
    assert_eq!(
        invalid(|c| c.windows.libs.clear()),
        Err(ConfigError::EmptyList("libs"))
    );
    assert_eq!(
        invalid(|c| c.banned.clear()),
        Err(ConfigError::EmptyList("banned"))
    );
    assert_eq!(
        invalid(|c| c.windows.api_sets = vec![" ".to_string()]),
        Err(ConfigError::EmptyValue("api_sets"))
    );
}

#[test]
fn the_qmake_variable_and_qt_version_must_be_named() {
    assert_eq!(
        invalid(|c| c.qmake_env = String::new()),
        Err(ConfigError::EmptyValue("qmake_env"))
    );
    assert_eq!(
        invalid(|c| c.qt_version = " ".to_string()),
        Err(ConfigError::EmptyValue("qt_version"))
    );
}

#[test]
fn the_gate_flag_must_be_named() {
    assert_eq!(
        invalid(|c| c.gate_flag = " ".to_string()),
        Err(ConfigError::EmptyValue("gate_flag"))
    );
}

#[test]
fn the_network_library_and_its_importers_must_be_plain_names() {
    assert_eq!(
        invalid(|c| c.windows.network.lib = "bin/Qt6Network.dll".to_string()),
        Err(ConfigError::NotPlain("network"))
    );
    assert_eq!(
        invalid(|c| c.windows.network.by.clear()),
        Err(ConfigError::EmptyList("network"))
    );
    assert_eq!(
        invalid(|c| c.windows.network.by = vec!["../Qt6Qml.dll".to_string()]),
        Err(ConfigError::NotPlain("network"))
    );
}

#[test]
fn the_network_library_and_its_importers_must_be_staged_libraries() {
    let unlisted = Err(ConfigError::NotListed("network", "libs"));
    assert_eq!(
        invalid(|c| c.windows.network.lib = "Qt6Net.dll".to_string()),
        unlisted
    );
    assert_eq!(
        invalid(|c| c.windows.network.by.push("Qt6Gui.dll".to_string())),
        unlisted
    );
}

#[test]
fn libraries_and_plugins_must_be_dlls() {
    assert_eq!(
        invalid(|c| c.windows.libs.push("helper.exe".to_string())),
        Err(ConfigError::NotType("libs", pe::LIB_EXT))
    );
    assert_eq!(
        invalid(|c| c.windows.plugins = vec!["platforms/qwindows".to_string()]),
        Err(ConfigError::NotType("plugins", pe::LIB_EXT))
    );
    assert!(invalid(|c| c.windows.libs.push("Qt6Svg.DLL".into())).is_ok());
}

#[test]
fn load_reads_the_section() {
    let json =
        serde_json::json!({ "workspace_root": "/ws", "metadata": { "stage": stage_json() } });
    let mut here = config();
    here.host = Host::here();
    assert_eq!(load(&json.to_string()).unwrap(), here);
}

#[test]
fn load_names_a_missing_section() {
    let json = r#"{"workspace_root": "/ws", "metadata": {}}"#;
    assert!(matches!(
        load(json),
        Err(LoadError::MissingSection("stage"))
    ));
}

#[test]
fn unknown_field_is_rejected() {
    let mut value = stage_json();
    value["bogus"] = serde_json::json!(1);
    assert!(serde_json::from_value::<StageConfig>(value).is_err());
}

#[test]
fn the_program_is_named_after_the_app() {
    let expected = format!("keyxtend{}", std::env::consts::EXE_SUFFIX);
    assert_eq!(config().program(), expected);
}

#[test]
fn the_worker_program_is_named_after_its_package() {
    let expected = format!("keyxtend-worker{}", std::env::consts::EXE_SUFFIX);
    assert_eq!(config().worker_program(), expected);
}

#[test]
fn the_plan_puts_the_programs_libraries_plugins_and_qml_in_place() {
    let release = std::env::temp_dir().join("out");
    let (q, c) = (qt(), config());
    let rel = |p: &str| paths::join_rel(PathBuf::new(), p);
    let copy = |from: PathBuf, to: &str| Copy { from, to: rel(to) };
    let built = |exe: &str| copy(release.join(exe), exe);
    let lib = |l: &str| copy(q.libs.join(l), l);
    let qml = |q_rel: &str, to: &str| copy(paths::join_rel(q.qml.clone(), q_rel), to);
    let helper = c.windows.setup.as_ref().unwrap().program();
    let expected = vec![
        built(&c.program()),
        built(&c.worker_program()),
        built(&helper),
        lib("Qt6Core.dll"),
        lib("Qt6Qml.dll"),
        lib("Qt6Quick.dll"),
        lib("Qt6Network.dll"),
        copy(
            paths::join_rel(q.plugins.clone(), "platforms/qwindows.dll"),
            "platforms/qwindows.dll",
        ),
        qml("QtQuick/qmldir", "qml/QtQuick/qmldir"),
        qml(
            "QtQuick/qtquick2plugin.dll",
            "qml/QtQuick/qtquick2plugin.dll",
        ),
    ];
    assert_eq!(plan(&c, &q, &release), Ok(expected));
}

#[test]
fn what_the_stage_builds_is_the_programs_and_the_engines_parts_only() {
    let c = config();
    let os = c.os().unwrap();
    let engine = os.speaking().expect("the test table's worker speaks");
    let helper = os.setup.as_ref().unwrap().program();
    let mut wanted = vec![
        os.bin().join(c.program()),
        os.bin().join(c.worker_program()),
        os.bin().join(helper),
    ];
    wanted.extend(engine.parts().map(|p| os.bin().join(p)));
    assert_eq!(built(&c, os), wanted);
}
