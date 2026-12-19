//! The build script's choices, shared with its test: every release build opens no console, only a release build without
//! a gate-only feature asks for uiAccess, and a Linux release program finds Qt through its RUNPATH, `$ORIGIN/../lib`.

/// Cargo's release profile; debug builds keep a console and run unsigned, which Windows would refuse with uiAccess.
pub const RELEASE: &str = "release";
/// The variables Cargo sets for the build script while a gate-only feature (`gate-input`, `gate-voice`) is on.
pub const GATE_VARS: [&str; 2] = ["CARGO_FEATURE_GATE_INPUT", "CARGO_FEATURE_GATE_VOICE"];

/// True when a `profile` build opens no console window, which would take the foreground: every release build.
pub fn no_console(profile: &str) -> bool {
    profile == RELEASE
}

/// True when the manifest asks for uiAccess: a build with no console that is no `gate` build, which runs unsigned and
/// so must never hold uiAccess.
pub fn ui_access(profile: &str, gate: bool) -> bool {
    no_console(profile) && !gate
}

/// The system, as Cargo names it, whose release program finds Qt's libraries by a RUNPATH.
pub const LINUX: &str = "linux";
/// The loader's token for the program's own folder, the step up one folder, and what joins a path's parts.
const ORIGIN: &str = "$ORIGIN";
const UP: &str = "..";
const SEP: &str = "/";
/// The root manifest's keys down to the stage's Linux layout, and its program and library folders.
const LAYOUT: [&str; 5] = ["workspace", "metadata", "stage", "linux", "layout"];
const BIN: &str = "bin";
const LIB: &str = "lib";

/// True when a `profile` build for system `os` links the RUNPATH: a Linux release build, which the stage ships.
pub fn links_runpath(profile: &str, os: &str) -> bool {
    profile == RELEASE && os == LINUX
}

/// The RUNPATH from the program's folder to Qt's libraries, as the root manifest `text` lays out the Linux stage.
///
/// # Errors
/// When the manifest does not read or lacks the layout's folders.
pub fn runpath(text: &str) -> Result<String, String> {
    let root: toml::Value = toml::from_str(text).map_err(|e| e.to_string())?;
    let layout = LAYOUT.iter().try_fold(&root, |at, key| at.get(key));
    let dir = |key: &str| {
        let value = layout
            .and_then(|l| l.get(key))
            .and_then(toml::Value::as_str);
        value.ok_or_else(|| format!("the stage's Linux layout names no {key} folder"))
    };
    let ups = dir(BIN)?.split(SEP).map(|_| UP);
    let parts: Vec<&str> = std::iter::once(ORIGIN)
        .chain(ups)
        .chain([dir(LIB)?])
        .collect();
    Ok(parts.join(SEP))
}
