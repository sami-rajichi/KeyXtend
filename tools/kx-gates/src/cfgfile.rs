//! Where kx-gates' settings are: beside the running exe first, else in the crate folder; with uiAccess, only beside
//! the exe, as the crate folder is user-writable.
#![cfg(windows)]

use std::path::{Path, PathBuf};

use kx_platform_windows::uiaccess;

/// File name of the gate settings.
pub const FILE: &str = "kx-gates.toml";
/// File name of the settings of the gates P3 adds; it is read only from the folder of `FILE`.
pub const P3_FILE: &str = "kx-gates-p3.toml";
/// File name of the settings P4 adds; it is read only from the folder of `FILE`.
pub const P4_FILE: &str = "kx-gates-p4.toml";
/// File name of the settings P5 adds; it is read only from the folder of `FILE`.
pub const P5_FILE: &str = "kx-gates-p5.toml";
/// File name of the settings P7 adds; it is read only from the folder of `FILE`.
pub const P7_FILE: &str = "kx-gates-p7.toml";
/// File name of the settings P8 adds; it is read only from the folder of `FILE`.
pub const P8_FILE: &str = "kx-gates-p8.toml";
/// File name of the settings P9 adds; it is read only from the folder of `FILE`.
pub const P9_FILE: &str = "kx-gates-p9.toml";
/// File name of the settings P10 adds; it is read only from the folder of `FILE`.
pub const P10_FILE: &str = "kx-gates-p10.toml";
/// File name of the settings P11 adds; it is read only from the folder of `FILE`.
pub const P11_FILE: &str = "kx-gates-p11.toml";
/// File name of the settings P12 adds; it is read only from the folder of `FILE`.
pub const P12_FILE: &str = "kx-gates-p12.toml";
/// File name of the settings P13 adds; it is read only from the folder of `FILE`.
pub const P13_FILE: &str = "kx-gates-p13.toml";
/// A file of `shots` by the rest of its name after `kx-gates-shots`, with its text.
macro_rules! shots {
    ($rest:literal) => {
        (
            concat!("kx-gates-shots", $rest, ".toml"),
            include_str!(concat!("../kx-gates-shots", $rest, ".toml")),
        )
    };
}
/// The table of `shots`, then the scenes that it plays, chapter by chapter, with what only they need (`cfgload.rs`); a new
/// chapter adds a file. They are built in, so an edit of the repo never reaches a run of an earlier build.
pub const SHOTS: [(&str, &str); 20] = [
    shots!(""),
    shots!("-zooms"),
    shots!("-mouse"),
    shots!("-mouse-settings"),
    shots!("-start"),
    shots!("-beside"),
    shots!("-shortcuts"),
    shots!("-settings"),
    shots!("-look"),
    shots!("-words"),
    shots!("-scroll"),
    shots!("-tools"),
    shots!("-made"),
    shots!("-copies"),
    shots!("-fill"),
    shots!("-selected"),
    shots!("-wrong"),
    shots!("-voice"),
    shots!("-voice-pages"),
    shots!("-snip"),
];
/// This PC's own values, git-ignored and optional; read only from the folder of `FILE`, so with uiAccess only beside
/// the exe, never from the user-writable repo.
pub const LOCAL_FILE: &str = "kx-gates.local.toml";
/// The only keys `LOCAL_FILE` may set, by section; a tracked file never sets them.
pub const LOCAL_KEYS: [(&str, &str); 2] = [("g22_bench", "models_dir"), ("g22_cloud", "daily_dir")];
/// kx-gates' own settings files that it reads, in their order.
pub const OWN: [&str; 11] = [
    FILE, P3_FILE, P4_FILE, P5_FILE, P7_FILE, P8_FILE, P9_FILE, P10_FILE, P11_FILE, P12_FILE,
    P13_FILE,
];
/// Every settings file kx-gates reads: its own, the spike's and target-window's.
pub const ALL: [&str; 13] = [
    FILE,
    P3_FILE,
    P4_FILE,
    P5_FILE,
    P7_FILE,
    P8_FILE,
    P9_FILE,
    P10_FILE,
    P11_FILE,
    P12_FILE,
    P13_FILE,
    spike_core::config::FILE,
    kx_target_window::config::FILE,
];

/// The folder kx-gates' own settings are read from, for an exe in `exe_dir`; `present` says whether a file sits beside
/// it. With `ui_access`, every file in `ALL` must sit there; without, `FILE` beside it wins over `crate_dir`; unknown,
/// none is read.
pub fn choose(
    exe_dir: Option<&Path>,
    crate_dir: &Path,
    ui_access: Result<bool, String>,
    present: impl Fn(&str) -> bool,
) -> Result<PathBuf, String> {
    let ui_access = ui_access.map_err(|e| {
        format!("kx-gates reads no settings without knowing whether it has uiAccess: {e}")
    })?;
    if !ui_access {
        let beside = exe_dir.filter(|_| present(FILE));
        return Ok(beside.unwrap_or(crate_dir).to_path_buf());
    }
    let dir = exe_dir.ok_or("kx-gates has uiAccess but no exe folder to read its settings from")?;
    let missing: Vec<&str> = ALL.into_iter().filter(|name| !present(name)).collect();
    if missing.is_empty() {
        return Ok(dir.to_path_buf());
    }
    Err(format!(
        "kx-gates has uiAccess, so it reads its settings only beside its exe in {}: {} missing. Put {} beside the \
         built kx-gates.exe before `cargo xtask dev-install`.",
        dir.display(),
        missing.join(", "),
        ALL.join(", ")
    ))
}

/// Where `FILE` is for this run, by `choose`.
pub fn path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().ok();
    let exe_dir = exe.as_deref().and_then(Path::parent);
    let present = |name: &str| exe_dir.is_some_and(|dir| dir.join(name).is_file());
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui_access = uiaccess::check().map_err(|e| e.to_string());
    Ok(choose(exe_dir, crate_dir, ui_access, present)?.join(FILE))
}

#[cfg(test)]
mod tests;
