//! Every fact the Windows installer is built with, each read from its one source: the workspace's version and project,
//! the programs' table, the adapters' tables (sign-in entry, helper, names, media libraries), kx-ui's texts and the
//! news table's website.

use std::collections::BTreeMap;
use std::path::Path;

use kx_platform::APP_DIR_NAME;
use serde::Deserialize;

use super::config::DistConfig;
use super::version::{self, Release};
use super::{DistError, codes, titles};
use crate::devtools::paths::{self, join_rel};
use crate::devtools::signin::{self, entry};

#[path = "../../../crates/kx-platform-windows/src/names.rs"]
#[rustfmt::skip]
mod names;
#[allow(dead_code, reason = "Only the helper reads its key and certificate.")]
#[path = "../../../crates/kx-platform-windows/src/sign/table.rs"]
#[rustfmt::skip]
pub(super) mod sign;

/// The news table, whose download page is the project's website.
const NEWS: &str = include_str!("../../../crates/kx-mod-news/news.toml");
/// What stands for the program in the sign-in entry the installer writes: Inno's own install folder.
const APP_FOLDER: &str = r"{app}\";
/// A Windows program's extension, whatever system builds the installer.
const EXE: &str = "exe";
/// Fluent texts' extension.
const FTL: &str = "ftl";

/// What the installer says and does, all read before anything is built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Facts {
    pub product: String,
    pub maker: String,
    pub version: Release,
    /// The project's page, and the maker's above it.
    pub repository: String,
    /// The page for problems.
    pub problems: String,
    /// The website, the news table's download page.
    pub website: String,
    /// The file on it that names the newest version.
    pub newest: String,
    /// The app's name, as its mutex and the Settings group start.
    pub app: String,
    pub mutex: String,
    pub settings_id: String,
    /// The Settings icon's place among the program's icons.
    pub settings_icon: usize,
    /// The Settings window's title in each language.
    pub settings_names: Vec<(String, String)>,
    /// The start at sign-in entry, its program in Inno's install folder.
    pub entry: entry::Entry,
    pub marks: String,
    /// The helper's switches and codes, and every code it ends with by name, the lowest first.
    pub sign: sign::Table,
    pub codes: Vec<(String, u8)>,
    /// The libraries a Windows "N" edition lacks.
    pub media: Vec<String>,
}

/// The parts of `cargo metadata` JSON read here.
#[derive(Deserialize)]
struct Raw {
    packages: Vec<RawPackage>,
    metadata: RawMeta,
}

#[derive(Deserialize)]
struct RawPackage {
    name: String,
    version: String,
    repository: Option<String>,
}

#[derive(Deserialize)]
struct RawMeta {
    programs: Programs,
}

/// `[workspace.metadata.programs]`: the product, its maker, the project page's part for problems, and each program's own
/// table.
#[derive(Deserialize)]
struct Programs {
    product: String,
    maker: String,
    problems: String,
    #[serde(flatten)]
    each: BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct Media {
    media_dlls: Vec<String>,
}

#[derive(Deserialize)]
struct News {
    address: String,
    page: String,
}

impl News {
    /// The table, and the name of its small file under its page.
    fn read() -> Option<(Self, String)> {
        let news: Self = toml::from_str(NEWS).ok()?;
        let newest = news.address.strip_prefix(&news.page)?.to_owned();
        paths::is_plain_name(&newest).then_some((news, newest))
    }
}

impl Facts {
    /// Reads every fact for the app package `app` from `json`, the workspace at `root` and the settings `config`.
    pub(super) fn read(
        json: &str,
        root: &Path,
        app: &str,
        config: &DistConfig,
    ) -> Result<Self, DistError> {
        let raw: Raw = serde_json::from_str(json).map_err(|e| DistError::Text(e.to_string()))?;
        let package = raw.packages.iter().find(|p| p.name == app);
        let package = package.ok_or_else(|| DistError::Text(format!("the package {app}")))?;
        let version = version::release(&package.version).map_err(DistError::Version)?;
        let repository = package.repository.clone();
        let repository = repository.ok_or_else(|| text("the repository"))?;
        let program = format!("{APP_FOLDER}{app}.{EXE}");
        let entry = entry::of(&program).ok_or_else(|| text("signin.toml"))?;
        let (news, newest) = News::read().ok_or_else(|| text("news.toml"))?;
        let marks = signin::marks().ok_or_else(|| text("signin.toml"))?;
        Ok(Self {
            settings_icon: settings_icon(
                &raw.metadata.programs,
                app,
                &config.windows.settings_icon,
            )?,
            settings_names: settings_names(root, config)?,
            product: raw.metadata.programs.product,
            maker: raw.metadata.programs.maker,
            version,
            problems: format!("{repository}/{}", raw.metadata.programs.problems),
            repository,
            website: news.page,
            newest,
            app: APP_DIR_NAME.to_owned(),
            mutex: names::mutex(APP_DIR_NAME),
            settings_id: names::settings_id(APP_DIR_NAME),
            entry,
            marks,
            sign: sign::TABLE.clone().ok_or_else(|| text("sign.toml"))?,
            codes: codes::all().map_err(DistError::Text)?,
            media: media(&join_rel(root.to_path_buf(), &config.windows.media))?,
        })
    }
}

/// The error for a text that did not read.
fn text(what: &str) -> DistError {
    DistError::Text(what.to_owned())
}

/// The place of the made icon `icon` among the icons the program of package `app` holds.
fn settings_icon(programs: &Programs, app: &str, icon: &str) -> Result<usize, DistError> {
    let icons = programs
        .each
        .get(app)
        .and_then(|p| p.get("icons"))
        .and_then(|i| i.as_array());
    let place = icons.and_then(|list| list.iter().position(|n| n.as_str() == Some(icon)));
    place.ok_or_else(|| DistError::Text(format!("the icon {icon} of {app}")))
}

/// The Settings window's title in each language of `config`.
fn settings_names(root: &Path, config: &DistConfig) -> Result<Vec<(String, String)>, DistError> {
    let dir = join_rel(root.to_path_buf(), &config.titles.dir);
    let read = |lang: &String| {
        let file = dir.join(lang).with_extension(FTL);
        let body = std::fs::read_to_string(&file)?;
        let name = titles::title(&body, &config.titles);
        name.map(|n| (lang.clone(), n))
            .ok_or_else(|| text(&format!("the Settings title in {lang}.{FTL}")))
    };
    config.languages.iter().map(read).collect()
}

/// The media libraries the recorder's table at `file` names.
fn media(file: &Path) -> Result<Vec<String>, DistError> {
    let body = std::fs::read_to_string(file)?;
    let table: Media = toml::from_str(&body).map_err(|_| text("the recorder's table"))?;
    Ok(table.media_dlls)
}

#[cfg(test)]
pub(super) mod tests;
