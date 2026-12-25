//! The website's settings from `[workspace.metadata.site]`, and the checks that keep them plain.

use std::collections::BTreeMap;

use kx_theme::Rgba;
use serde::Deserialize;

use super::address::{REPOSITORY, SCHEME, WEBSITE};
use super::browser::BrowserConfig;
use super::offers::Part;
use super::settings::OWNER;
use super::shots::Look;
use crate::config::ConfigError;
use crate::devtools::config::first_failing;
use crate::devtools::paths::{is_plain_name, is_relative_plain};

/// What stands around a variable font's axes in its file name.
const AXES: [char; 2] = ['[', ']'];

/// Settings for `cargo xtask site`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SiteConfig {
    /// Folder, under the workspace root, of the sources.
    pub from: String,
    /// Folder, under the workspace root, of the made file, and its name.
    pub out_dir: String,
    pub file: String,
    /// The most the file may weigh, in MB.
    pub limit_mb: u64,
    /// Pictures and fonts kept elsewhere in the project, by the name the sources give them.
    pub pictures: BTreeMap<String, String>,
    /// The ground the app's pictures are taken on, by day and in the evening.
    pub(in crate::site) paper: BTreeMap<Look, Rgba>,
    /// The web addresses the page may lead to, each with what lies under it.
    pub links: Vec<String>,
    /// The parts of the page that wait for a switch, by their names.
    pub parts: BTreeMap<String, Part>,
    /// The folders of a setting's owner, with `{owner}` for its section.
    pub settings: Vec<String>,
    /// The app's folder of `<language>.ftl` files, its own and those of its folders.
    pub app_texts: String,
    /// The kinds of file a text may name; any other word with a dot inside counts as a web address.
    pub files: Vec<String>,
    /// The app's sounds that the page plays, by their events' names.
    pub sounds: Vec<String>,
    /// Names the site's scripts may not hold.
    pub banned: Vec<String>,
    /// The browser that opens the test page.
    pub(in crate::site) browser: BrowserConfig,
}

impl SiteConfig {
    /// Rejects names and paths that are not plain, no limit, and lists that hold nothing or something blank.
    pub(crate) fn validate(&self) -> Result<(), ConfigError> {
        let rel = [
            ("from", &self.from),
            ("out_dir", &self.out_dir),
            ("app_texts", &self.app_texts),
        ];
        first_failing(&rel, is_relative_plain, ConfigError::NotRelative)?;
        if !is_plain_name(&self.file) {
            return Err(ConfigError::NotPlain("file"));
        }
        if self.limit_mb == 0 {
            return Err(ConfigError::ZeroValue("limit_mb"));
        }
        // A variable font's file name holds its axes in brackets; this file is only read, so they do no harm.
        let plain = |(name, path): (&String, &String)| {
            is_relative_plain(name) && is_relative_plain(&path.replace(AXES, ""))
        };
        if !self.pictures.iter().all(plain) {
            return Err(ConfigError::NotRelative("pictures"));
        }
        if !Look::ALL.iter().all(|look| self.paper.contains_key(look)) {
            return Err(ConfigError::Lacks("paper", "a colour for each lamp"));
        }
        if self.parts.values().any(|p| p.gives.trim().is_empty()) {
            return Err(ConfigError::EmptyValue("parts"));
        }
        self.browser.validate()?;
        self.check_lists()
    }

    /// Each list holds something, and each entry what its kind needs.
    fn check_lists(&self) -> Result<(), ConfigError> {
        let lists = [
            ("links", &self.links),
            ("settings", &self.settings),
            ("files", &self.files),
            ("banned", &self.banned),
        ];
        if let Some((name, _)) = lists.iter().find(|(_, l)| l.is_empty()) {
            return Err(ConfigError::EmptyList(name));
        }
        if self.banned.iter().any(|b| b.trim().is_empty()) {
            return Err(ConfigError::BlankEntry("banned"));
        }
        let known = |l: &String| l == REPOSITORY || l == WEBSITE || l.starts_with(SCHEME);
        if !self.links.iter().all(known) {
            return Err(ConfigError::Lacks("links", "https addresses"));
        }
        if !self.settings.iter().all(|s| s.contains(OWNER)) {
            return Err(ConfigError::Lacks("settings", OWNER));
        }
        let mut folders = self.settings.iter().map(|s| s.replace(OWNER, "x"));
        if !folders.all(|f| is_relative_plain(&f)) {
            return Err(ConfigError::NotRelative("settings"));
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The shipped table, read from the root manifest.
    pub(crate) fn shipped() -> SiteConfig {
        let text = include_str!("../../../Cargo.toml");
        let manifest: toml::Value = toml::from_str(text).unwrap();
        let site = &manifest["workspace"]["metadata"]["site"];
        site.clone().try_into().unwrap()
    }

    #[test]
    fn the_shipped_table_reads_and_checks() {
        assert_eq!(shipped().validate(), Ok(()));
    }

    #[test]
    fn a_variable_fonts_name_is_taken() {
        let mut c = shipped();
        let path = "fonts/Some[wdth,wght].ttf";
        c.pictures.insert("some.ttf".into(), path.into());
        assert_eq!(c.validate(), Ok(()));
    }

    #[test]
    fn a_table_that_cannot_serve_is_refused() {
        let broken: [fn(&mut SiteConfig); 12] = [
            |c| c.from = "../site".into(),
            |c| c.out_dir = String::new(),
            |c| c.file = "a/b.html".into(),
            |c| c.limit_mb = 0,
            |c| c.paper.clear(),
            |c| c.links.push("http://example.com".into()),
            |c| c.settings = vec!["crates/kx-ui".into()],
            |c| c.app_texts.clear(),
            |c| c.files.clear(),
            |c| c.parts.get_mut("winget").unwrap().gives.clear(),
            |c| c.banned.push(" ".into()),
            |c| {
                c.pictures.insert("x.svg".into(), "../x.svg".into());
            },
        ];
        for (n, change) in broken.iter().enumerate() {
            let mut c = shipped();
            change(&mut c);
            assert!(c.validate().is_err(), "change {n}");
        }
    }
}
