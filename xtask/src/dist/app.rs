//! What the app's Linux adapter says a package brings, from its own tables, taken in by their paths, as the build tool
//! depends on no adapter (tidy rule D2): the mouse rule (ADR-0100), everyone's start at sign-in (ADR-0110), and how the
//! kernel shows a program whose file is gone.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::fill::{Values, fill, template};

#[path = "../../../crates/kx-platform-linux/src/signin/written.rs"]
#[rustfmt::skip]
pub(super) mod written;

/// The adapter's tables.
const SIGN_IN: &str = include_str!("../../../crates/kx-platform-linux/src/signin.toml");
const POINTER: &str = include_str!("../../../crates/kx-platform-linux/src/pointer.toml");
const INSTANCE: &str = include_str!("../../../crates/kx-platform-unix/src/instance.toml");
const DIRS: &str = include_str!("../../../crates/kx-platform-linux/src/dirs.toml");
const LAYOUTS: &str = include_str!("../../../crates/kx-platform-linux/src/layouts.toml");
/// The step that takes the mouse rule's rights back, and the one that ends running copies, under the workspace root.
const UNRULE: &str = "packaging/linux/unrule.sh";
const ENDS: &str = "packaging/linux/ends.sh";

/// The start at sign-in's entry, and where the PC keeps everyone's.
#[derive(Deserialize)]
struct SignIn {
    file: String,
    folder: String,
    dirs: String,
    entry: String,
    shown: BTreeMap<String, String>,
    kept: String,
    keys: Keys,
}

/// The keys a desktop's own page turns an entry off with.
#[derive(Deserialize)]
struct Keys {
    hidden: String,
    enabled: String,
}

/// The variable that names the person's data folder, and the folder in their home without it.
#[derive(Deserialize)]
struct Dirs {
    own: String,
    in_home: Vec<String>,
}

/// The same of their settings folder, which the layouts' table holds.
#[derive(Deserialize)]
struct Layouts {
    config: Config,
}

#[derive(Deserialize)]
struct Config {
    var: String,
    fallback: String,
}

/// The mouse hook's devices and its setup.
#[derive(Deserialize)]
struct Pointer {
    devices: Devices,
    setup: Setup,
}

#[derive(Deserialize)]
struct Devices {
    uinput: String,
}

#[derive(Deserialize)]
struct Setup {
    packaged: String,
    rule: String,
    tag: String,
    rights: String,
    apply: String,
    lines: Vec<String>,
}

/// The one-copy table's part on how a process shows.
#[derive(Deserialize)]
struct Instance {
    proc: Proc,
}

#[derive(Deserialize)]
struct Proc {
    gone: String,
}

/// What the package brings for the app.
pub(super) struct App {
    /// The mouse rule's file, and its text.
    pub rule: (String, String),
    /// The step that has the system read its rules again and act on them.
    pub apply: String,
    /// The device the app's copies of mice are made through, the rule's mark on it and on mice, and the system's own mark
    /// that gives the rights.
    pub uinput: String,
    pub tag: String,
    pub rights: String,
    /// What the kernel puts after a running program's path once its file is gone.
    pub gone: String,
    /// The start at sign-in: its file's name, its place in the PC's autostart folder, and its text.
    pub start: (String, String, String),
}

impl App {
    /// The parts for the program `app`, a command in the folder `command`; every place is a path from the system's root.
    pub(super) fn read(command: &str, app: &str) -> Result<Self, String> {
        let sign_in: SignIn = toml::from_str(SIGN_IN).map_err(|e| e.to_string())?;
        let Pointer { devices, setup } = toml::from_str(POINTER).map_err(|e| e.to_string())?;
        let Instance { proc } = toml::from_str(INSTANCE).map_err(|e| e.to_string())?;
        let SignIn { file, folder, .. } = &sign_in;
        let place = from_root(&format!("{}/{folder}/{file}", sign_in.dirs));
        let entry = written::entry(&sign_in.entry, &sign_in.shown, &format!("/{command}/{app}"));
        let entry = format!("{}\n", entry.trim());
        Ok(Self {
            rule: (
                from_root(&setup.packaged),
                format!("{}\n", setup.lines.join("\n")),
            ),
            apply: setup.apply,
            uinput: devices.uinput,
            tag: setup.tag,
            rights: setup.rights,
            gone: proc.gone,
            start: (sign_in.file, place, entry),
        })
    }

    /// The step that takes the mouse rule's rights back once its file is gone, for the workspace at `root`, whose udev
    /// keeps the file `control`, with the `product`'s name before its one message.
    pub(super) fn unrule(
        &self,
        root: &Path,
        control: &str,
        product: &str,
    ) -> Result<String, String> {
        let values = Values::from([
            ("apply", self.apply.clone()),
            ("control", control.to_owned()),
            ("uinput", self.uinput.clone()),
            ("tag", self.tag.clone()),
            ("rights", self.rights.clone()),
            ("product", product.to_owned()),
        ]);
        let text = fill(&template(root, UNRULE)?, &values)?;
        Ok(text.trim_end().to_owned())
    }
}

/// The step that ends running copies, for the workspace at `root`.
pub(super) fn ends(root: &Path) -> Result<String, String> {
    Ok(template(root, ENDS)?.trim_end().to_owned())
}

/// What the app keeps in a person's own folders, which the one command puts there or takes away.
pub(super) struct Own {
    /// The variables that name their data and settings folders, and those folders in the home without them.
    pub data: (String, String),
    pub config: (String, String),
    /// The start at sign-in in the settings folder, and the pattern of a line that turns it off.
    pub entry: String,
    pub off: String,
    /// The mouse rule the app's own setup writes.
    pub rule: String,
    /// The script's copy in the program's folder, by which the app knows that no package brought it.
    pub kept: String,
}

impl Own {
    /// The parts, from the adapter's tables.
    pub(super) fn read() -> Result<Self, String> {
        let sign_in: SignIn = toml::from_str(SIGN_IN).map_err(|e| e.to_string())?;
        let pointer: Pointer = toml::from_str(POINTER).map_err(|e| e.to_string())?;
        let dirs: Dirs = toml::from_str(DIRS).map_err(|e| e.to_string())?;
        let Layouts { config } = toml::from_str(LAYOUTS).map_err(|e| e.to_string())?;
        let Keys { hidden, enabled } = sign_in.keys;
        Ok(Self {
            data: (dirs.own, dirs.in_home.join("/")),
            config: (config.var, config.fallback),
            entry: format!("{}/{}", sign_in.folder, sign_in.file),
            off: format!("^({hidden}=true|{enabled}=false)$"),
            rule: pointer.setup.rule,
            kept: sign_in.kept,
        })
    }
}

/// The absolute `path` as a path from the system's root.
fn from_root(path: &str) -> String {
    path.trim_start_matches('/').to_owned()
}
