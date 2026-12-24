//! The facts the page is filled with, each from its one source: the version and the project, the programs' table, the
//! packages' names and addresses, the news table's website, each language's direction, any setting's default, any text of
//! the app and any colour of a theme.

use std::collections::BTreeMap;

use kx_module_api::is_rtl;
use serde::Deserialize;

use super::app::App;
use super::colours;
use super::ftl::fill::{Fact, Give};
use super::settings::Settings;
use super::texts::Texts;
use crate::dist::Download;

/// The news table, whose download page is the project's website.
const NEWS: &str = include_str!("../../../crates/kx-mod-news/news.toml");
/// The facts' names: a language's tag and direction, and what starts a setting's, an app text's and a colour's.
const LANG: &str = "lang";
const DIR: &str = "dir";
const SETTING: &str = "set-";
pub(super) const APP: &str = "app-";
pub(super) const COLOUR: &str = "kx-";
/// What follows a package's name for its address.
const ADDRESS: &str = "-url";
/// The text that gives each language's own name, whose letters give its direction.
pub(super) const LANGUAGE: &str = "language";
const RTL: &str = "rtl";
const LTR: &str = "ltr";

/// The parts of `cargo metadata` JSON read here.
#[derive(Deserialize)]
struct Raw {
    packages: Vec<Package>,
    metadata: Meta,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    repository: Option<String>,
}

#[derive(Deserialize)]
struct Meta {
    programs: Programs,
}

#[derive(Deserialize)]
struct Programs {
    product: String,
    maker: String,
}

#[derive(Deserialize)]
struct News {
    page: String,
}

/// The project's facts, before any language or setting.
#[derive(Debug, Clone)]
pub(super) struct Project {
    pub product: String,
    pub maker: String,
    pub version: String,
    pub repository: String,
    pub website: String,
}

impl Project {
    /// Reads the facts of the app package `app` from `cargo metadata` JSON.
    pub(super) fn read(json: &str, app: &str) -> Result<Self, String> {
        let raw: Raw = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let package = raw.packages.into_iter().find(|p| p.name == app);
        let package = package.ok_or_else(|| format!("no package is named {app}"))?;
        let news: News = toml::from_str(NEWS).map_err(|e| format!("news.toml: {e}"))?;
        Ok(Self {
            product: raw.metadata.programs.product,
            maker: raw.metadata.programs.maker,
            version: package.version,
            repository: package
                .repository
                .ok_or_else(|| format!("{app} names no repository"))?,
            website: news.page,
        })
    }
}

/// Every fact, by its name.
#[derive(Debug)]
pub(super) struct Facts {
    named: BTreeMap<String, String>,
    /// Each language's direction.
    dirs: BTreeMap<String, &'static str>,
    settings: Settings,
    app: App,
}

impl Facts {
    /// The facts of `project`, its `downloads`, the languages of `texts`, the `settings` and the `app`'s texts.
    pub(super) fn new(
        project: Project,
        downloads: Vec<Download>,
        texts: &[Texts],
        settings: Settings,
        app: App,
    ) -> Self {
        let mut named = BTreeMap::from([
            ("product".to_owned(), project.product),
            ("maker".to_owned(), project.maker),
            ("version".to_owned(), project.version),
            ("repository".to_owned(), project.repository),
            ("website".to_owned(), project.website),
        ]);
        for one in downloads {
            named.insert(format!("{}{ADDRESS}", one.id), one.address);
            named.insert(one.id.to_owned(), one.file);
        }
        let none = |_: &str| Err(String::new());
        let dir = |t: &Texts| {
            let name = t.words(LANGUAGE, &none).unwrap_or_default();
            (t.lang.clone(), if is_rtl(&name) { RTL } else { LTR })
        };
        Self {
            named,
            dirs: texts.iter().map(dir).collect(),
            settings,
            app,
        }
    }

    /// The fact `name` as a person reads it in `lang`.
    pub(super) fn say(&self, lang: &str, name: &str) -> Result<String, String> {
        if let Some(setting) = name.strip_prefix(SETTING) {
            return self.settings.say(self.app.texts(lang)?, setting);
        }
        if let Some(text) = name.strip_prefix(APP) {
            // The app's own `$lang` is a language's name and not its tag, so only the facts with one meaning count.
            let named: Give = &|n| {
                self.named
                    .get(n)
                    .cloned()
                    .map(Fact::Words)
                    .ok_or(String::new())
            };
            return self.app.say(lang, text, named);
        }
        if name.starts_with(COLOUR) {
            return Err(format!(
                "{name} is a colour, which stands only in a style or in data"
            ));
        }
        self.plain(lang, name)
    }

    /// The fact `name` as data: a setting's own value, a colour, or the words of any other.
    pub(super) fn raw(&self, lang: &str, name: &str) -> Result<serde_json::Value, String> {
        if let Some(setting) = name.strip_prefix(SETTING) {
            return self.settings.raw(setting);
        }
        if name.starts_with(COLOUR) {
            return colours::find(name).map(Into::into);
        }
        self.say(lang, name).map(Into::into)
    }

    /// The fact `name`, which is no setting's.
    fn plain(&self, lang: &str, name: &str) -> Result<String, String> {
        let found = match name {
            LANG => Some(lang.to_owned()),
            DIR => self.dirs.get(lang).map(|&d| d.to_owned()),
            _ => self.named.get(name).cloned(),
        };
        found.ok_or_else(|| format!("no fact is named {name}"))
    }
}
