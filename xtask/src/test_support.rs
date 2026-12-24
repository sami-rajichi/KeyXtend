//! Shared helpers for unit tests: unique temp folders and test configs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::config::{DcoConfig, HostWord, TidyConfig};
use crate::devtools::config::DevToolsConfig;
use crate::devtools::stage::{Host, StageConfig, WorkerPart};

static UNIQUE: AtomicU32 = AtomicU32::new(0);

/// A fresh, not-yet-existing folder under the OS temp dir, unique across parallel tests.
pub(crate) fn unique_temp_dir(label: &str) -> PathBuf {
    let n = UNIQUE.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("kx-xtask-{label}-{}-{n}", std::process::id()))
}

/// A temp folder that is created now and deleted when dropped, even if a test fails.
pub(crate) struct TempDir(PathBuf);

impl TempDir {
    /// Creates a fresh folder named after `label`.
    pub(crate) fn new(label: &str) -> Self {
        let path = unique_temp_dir(label);
        std::fs::create_dir_all(&path).expect("the temp folder can be created");
        Self(path)
    }

    /// The folder's path.
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // A leftover temp folder is harmless, so a failed delete is ignored.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Links the folder `link` to `target` with a symlink, which Unix allows without admin rights.
#[cfg(unix)]
pub(crate) fn make_dir_link(link: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

/// Links the folder `link` to `target` with a junction, which Windows allows without admin rights.
#[cfg(windows)]
pub(crate) fn make_dir_link(link: &Path, target: &Path) {
    let output = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap();
    assert!(output.status.success(), "mklink /J failed: {output:?}");
}

/// An environment with `pairs` set and nothing else.
pub(crate) fn fake_env(pairs: Vec<(&'static str, PathBuf)>) -> impl Fn(&str) -> Option<String> {
    move |k| {
        pairs
            .iter()
            .find(|(key, _)| *key == k)
            .map(|(_, v)| crate::devtools::paths::text(v))
    }
}

/// Owned copies of `items`.
fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(ToString::to_string).collect()
}

/// The one system name that a user text may not say under a plain key.
fn windows_word() -> HostWord {
    HostWord {
        word: "Windows".to_string(),
        suffix: "-windows".to_string(),
    }
}

/// A trimmed copy of the project's tidy config: the same limits, prefixes and app, but shorter lists.
pub(crate) fn tidy_config() -> TidyConfig {
    TidyConfig {
        max_file_lines: 400,
        warn_file_lines: 300,
        extensions: vec!["rs".to_string()],
        scan_dirs: vec!["tools".to_string(), "xtask".to_string()],
        skip_dirs: vec!["target".to_string()],
        app_dir: "apps".to_string(),
        tool_dir: "tools".to_string(),
        build_tool: "xtask".to_string(),
        module_prefix: "kx-mod-".to_string(),
        platform_prefix: "kx-platform-".to_string(),
        platform_shared: vec!["kx-platform-shared".to_string()],
        module_allowed: vec!["kx-module-api".to_string()],
        app: "keyxtend".to_string(),
        banned_network: vec!["reqwest".to_string()],
        banned_media: vec!["image".to_string()],
        banned_features: BTreeMap::from([("toml".to_string(), vec!["unbounded".to_string()])]),
        build_only_features: BTreeMap::from([("kx-theme".to_string(), vec!["files".to_string()])]),
        unsafe_attr: "#![forbid(unsafe_code)]".to_string(),
        deny_attr: "#![deny(unsafe_code)]".to_string(),
        root_kinds: strings(&["lib", "bin", "proc-macro"]),
        test_only: strings(&["kx-test-support", "kx-platform-fake"]),
        bridge_crate: "kx-ui".to_string(),
        bridge_dir: "src/bridges".to_string(),
        safety_tag: "// SAFETY:".to_string(),
        spawn_dirs: strings(&["apps", "crates"]),
        spawn_extensions: strings(&["rs", "h"]),
        banned_spawns: strings(&["std::process::Command", "QProcess"]),
        build_scripts: strings(&["build.rs", "qtbuild.rs"]),
        spawn_allowed: Vec::new(),
        apart: Vec::new(),
        text_dir: "i18n".to_string(),
        text_ext: "ftl".to_string(),
        host_words: vec![windows_word()],
        qml_dirs: strings(&["crates/kx-ui/qml"]),
        qml_extensions: strings(&["qml", "js"]),
        name_walks: strings(&["Object.values", "Object.keys", "Object.entries"]),
    }
}

/// Test dev-tools settings as `cargo metadata` prints them; `cargo xtask tidy` checks the real ones.
pub(crate) fn devtools_json() -> serde_json::Value {
    serde_json::json!({
        "cert_subject": "CN=KeyXtend Dev Test",
        "cert_days": 90,
        "cert_min_days": 14,
        "user_store": "My",
        "out_dir": "target/dev-tools",
        "cert_file": "keyxtend-dev.cer",
        "trust_launcher": "trust-dev-cert.cmd",
        "untrust_launcher": "untrust-dev-cert.cmd",
        "manifest_file": "manifest.xml",
        "signed_dir": "signed",
        "admin_error_file": "admin-error.txt",
        "scripts_dir": "xtask/scripts",
        "cert_script": "dev-cert.ps1",
        "admin_script": "dev-admin.ps1",
        "shell_root_env": "SystemRoot",
        "powershell": "System32/WindowsPowerShell/v1.0/powershell.exe",
        "install_dir": "KeyXtend-dev",
        "install_max_mb": 500,
        "secure_env": ["ProgramFiles", "ProgramFiles(x86)"],
        "sdk_bin": "C:\\Program Files (x86)\\Windows Kits\\10\\bin",
        "sdk_arch": "x64",
        "signtool": "signtool.exe",
        "mt": "mt.exe",
        "digest": "SHA256",
        "cancel_code": 1223,
        "fail_code": 1,
        "start_menu_env": "APPDATA",
        "start_menu_dir": "Microsoft/Windows/Start Menu/Programs",
        "shortcut": "KeyXtend (dev).lnk",
        "shortcut_script": "dev-shortcut.ps1",
        "profile_env": "USERPROFILE"
    })
}

/// The test dev-tools settings, deserialized.
pub(crate) fn devtools_config() -> DevToolsConfig {
    serde_json::from_value(devtools_json()).expect("the test settings are valid")
}

/// Test stage settings as `cargo metadata` prints them, with shorter lists than the project's.
pub(crate) fn stage_json() -> serde_json::Value {
    serde_json::json!({
        "app": "keyxtend",
        "worker": "keyxtend-worker",
        "out_dir": "target/stage",
        "max_mb": 80,
        "qmake_env": "QMAKE",
        "qt_version": "6.11.2",
        "qml_dir": "qml",
        "banned": ["tls", "networkinformation", "qmltooling"],
        "banned_ext": ["qml", "js", "mjs"],
        "gate_flag": "--sim-input",
        "worker_gate": { "feature": "gate" },
        "voice": { "from": "assets/voice", "notices": ["LICENSE"] },
        "private": private_json(),
        "windows": windows_json(),
        "linux": linux_json()
    })
}

/// The test names of the building PC's folders, with a C++ flag for every system this runs on.
fn private_json() -> serde_json::Value {
    let vars = ["CFLAGS", "CXXFLAGS"];
    let flag = serde_json::json!({ "flag": "-map={from}={to}", "first": false, "vars": vars, "spaces": false });
    serde_json::json!({
        "build_dir": "ship",
        "home": ["USERPROFILE", "HOME"],
        "user": ["USERNAME", "USER"],
        "pc": ["COMPUTERNAME", "HOSTNAME"],
        "tools": { "cargo": "CARGO_HOME", "rustup": "RUSTUP_HOME" },
        "words": { "home": "home", "qt": "qt", "root": "keyxtend", "target": "target", "user": "user", "pc": "pc" },
        "cpp": { "windows": flag, "linux": flag, "macos": flag }
    })
}

/// The test Windows table: PE files, all beside the program, which ships the worker with its engine's card part, and
/// the packs.
fn windows_json() -> serde_json::Value {
    serde_json::json!({
        "format": "pe",
        "libs_from": "QT_INSTALL_BINS",
        "libs": ["Qt6Core.dll", "Qt6Qml.dll", "Qt6Quick.dll", "Qt6Network.dll"],
        "plugins": ["platforms/qwindows.dll"],
        "qml": ["QtQuick/qmldir", "QtQuick/qtquick2plugin.dll"],
        "network": { "lib": "Qt6Network.dll", "by": ["Qt6Qml.dll", "Qt6Quick.dll"] },
        "api_sets": ["api-ms-", "ext-ms-"],
        "system_dir": "System32",
        "runtime": {
            "libs": ["msvcp140.dll", "vcruntime140.dll"],
            "family": ["msvcp140", "vcruntime140"],
            "finder_env": "ProgramFiles(x86)",
            "finder": "Installer/vswhere.exe",
            "ask": ["-latest", "-property", "installationPath"],
            "version": "Build/version.txt",
            "folder": "Redist",
            "arch": "x64",
            "set": ["Microsoft.VC", ".CRT"]
        },
        "worker": "engine",
        "engine": {
            "features": ["card"],
            "linked": ["transcribe.dll", "ggml.dll"],
            "loaded": ["ggml-cpu-x64.dll", "ggml-vulkan.dll"],
            "floor": "ggml-cpu-x64.dll",
            "driver": { "lib": "vulkan-1.dll", "by": ["ggml-vulkan.dll"] }
        },
        "words": true,
        "setup": { "package": "keyxtend-setup", "known": ["kernel32.dll", "ntdll.dll"], "delayed": ["crypt32.dll"] }
    })
}

/// The test Linux table: ELF files in Qt's own layout, with a QML plugin that may import the network library, and an
/// engine of processor parts alone that ships only once a test turns its worker on.
fn linux_json() -> serde_json::Value {
    serde_json::json!({
        "format": "elf",
        "libs_from": "QT_INSTALL_LIBS",
        "layout": { "bin": "bin", "lib": "lib", "plugins": "plugins" },
        "libs": ["libQt6Core.so.6", "libQt6Qml.so.6", "libQt6Network.so.6", "libicudata.so.73"],
        "plugins": ["platforms/libqxcb.so"],
        "qml": ["QtQuick/qmldir", "QtQuick/libqtquick2plugin.so"],
        "network": { "lib": "libQt6Network.so.6", "by": ["libQt6Qml.so.6", "libqtquick2plugin.so"] },
        "system": { "libc.so.6": ["libc6"], "libstdc++.so.6": ["libstdc++6"] },
        "base": { "name": "Old Linux", "newest": { "GLIBC": "2.35", "GLIBCXX": "3.4.30" },
            "named": ["GLIBCXX_TUNE_1"] },
        "worker": "none",
        "engine": {
            "linked": ["libtranscribe.so.0.6", "libggml.so.1"],
            "loaded": ["libggml-cpu-x64.so"],
            "floor": "libggml-cpu-x64.so"
        },
        "words": false
    })
}

/// The test stage settings, deserialized, run with Windows' table on every system.
pub(crate) fn stage_config() -> StageConfig {
    let config = serde_json::from_value(stage_json()).expect("the test settings are valid");
    StageConfig {
        host: Some(Host::Windows),
        ..config
    }
}

/// The test stage settings run with Linux's table.
pub(crate) fn linux_config() -> StageConfig {
    StageConfig {
        host: Some(Host::Linux),
        ..stage_config()
    }
}

/// The test stage settings run with Linux's table, its worker shipping with the engine.
pub(crate) fn linux_speaking() -> StageConfig {
    let mut config = linux_config();
    config.linux.worker = WorkerPart::Engine;
    config
}

/// `len` bytes that deflate cannot shrink: a xorshift stream.
pub(crate) fn noise(len: usize) -> Vec<u8> {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x.to_le_bytes()[0]
    };
    (0..len).map(|_| next()).collect()
}

/// The project's DCO config: the `Signed-off-by` trailer, with `dependabot[bot]` exempt.
pub(crate) fn dco_config() -> DcoConfig {
    DcoConfig {
        trailer: "Signed-off-by".to_string(),
        exempt_authors: vec!["dependabot[bot]".to_string()],
    }
}
