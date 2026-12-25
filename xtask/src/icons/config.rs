//! The icon tool's settings, from `[workspace.metadata.icons]` in `Cargo.toml`.

use std::path::PathBuf;

use serde::Deserialize;

use crate::config::ConfigError;
use crate::devtools::paths::{is_plain_name, is_relative_plain};
use crate::workspace::{self, LoadError};

/// The `workspace.metadata` section that names the icons, their sizes and their folders.
const SECTION: &str = "icons";

/// What `cargo xtask icons` makes, and where.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct IconsConfig {
    /// The assets folder, under the workspace root, whose icon folders hold the drawings.
    pub assets: String,
    /// The most a colour value of a made file may differ from a fresh render.
    pub tolerance: u8,
    /// Each icon to make.
    pub made: Vec<Icon>,
    /// Windows' files.
    pub windows: Windows,
    /// The Mac's files.
    pub macos: Macos,
    /// Linux's files.
    pub linux: Linux,
}

/// One icon: the name its files take, and its two drawings.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Icon {
    /// The name of its files, without their type.
    pub name: String,
    /// Its drawing, as `icons.toml` names it, such as `app.full`.
    pub full: String,
    /// Its drawing for few pixels, named the same way.
    pub small: String,
    /// Whether the Mac's file is made too.
    #[serde(default)]
    pub macos: bool,
}

/// Windows' `.ico` files.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Windows {
    /// Their folder, under the workspace root.
    pub out: String,
    /// The pixels of each picture inside.
    pub sizes: Vec<u16>,
    /// Pictures from this size up are PNG inside; smaller ones are bitmaps.
    pub png_from: u16,
}

/// The Mac's `.icns` files.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Macos {
    /// Their folder, under the workspace root.
    pub out: String,
    /// Each size in points, made for a plain and a Retina screen.
    pub points: Vec<u16>,
}

/// Linux's icon-theme files.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Linux {
    /// The icon theme's folder, under the workspace root.
    pub out: String,
    /// The pixels of each PNG.
    pub sizes: Vec<u16>,
}

impl IconsConfig {
    /// Refuses a path outside the workspace, a name that is not one file name, and an empty list or a zero size.
    fn validate(&self) -> Result<(), ConfigError> {
        let paths = [
            ("assets", &self.assets),
            ("windows.out", &self.windows.out),
            ("macos.out", &self.macos.out),
            ("linux.out", &self.linux.out),
        ];
        if let Some((name, _)) = paths.iter().find(|(_, p)| !is_relative_plain(p)) {
            return Err(ConfigError::NotRelative(name));
        }
        if self.made.is_empty() {
            return Err(ConfigError::EmptyList("made"));
        }
        if !self.made.iter().all(|i| is_plain_name(&i.name)) {
            return Err(ConfigError::NotPlain("made.name"));
        }
        let sizes = [
            ("windows.sizes", &self.windows.sizes),
            ("macos.points", &self.macos.points),
            ("linux.sizes", &self.linux.sizes),
        ];
        for (name, list) in sizes {
            if list.is_empty() {
                return Err(ConfigError::EmptyList(name));
            }
            if list.contains(&0) {
                return Err(ConfigError::ZeroValue(name));
            }
        }
        Ok(())
    }
}

/// Loads and checks `[workspace.metadata.icons]` from `cargo metadata` JSON, with the workspace root.
pub(super) fn load(json: &str) -> Result<(PathBuf, IconsConfig), LoadError> {
    let (root, config): (PathBuf, IconsConfig) = workspace::root_and_section(json, SECTION)?;
    config.validate().map_err(workspace::config_error)?;
    Ok((root, config))
}

#[cfg(test)]
mod tests;
