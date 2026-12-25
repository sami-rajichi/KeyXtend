//! Finds a browser of this computer that can be driven without a window: Edge, Chrome or Chromium.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::config::ConfigError;
use crate::devtools::paths::{SEP, is_relative_plain};

/// What stands around an environment variable's name in a place.
const NAMED: [char; 2] = ['{', '}'];

/// Settings for the commands that open the site in a browser.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::site) struct BrowserConfig {
    /// Where a browser may lie, the first found is used; `{NAME}` is the folder an environment variable gives.
    pub places: Vec<String>,
    /// The programs' names to look for in the folders of `PATH`, after those places.
    pub names: Vec<String>,
    /// How the browser is started, beside its profile and its port.
    pub flags: Vec<String>,
    /// The folder, under the workspace root, of all these commands make: the test page, the browsers' profiles while they
    /// run, and the saved pictures.
    pub dir: String,
    /// The test page's file name in it.
    pub page: String,
    /// The name of the pictures' folder in it.
    pub stills: String,
    /// How long one answer of the browser may take, in seconds.
    pub wait_s: u64,
    /// How many browsers run the tests side by side.
    pub at_once: usize,
}

impl BrowserConfig {
    /// Rejects empty lists, names and a folder that are not plain, no wait and no browser.
    pub(in crate::site) fn validate(&self) -> Result<(), ConfigError> {
        let lists = [("places", &self.places), ("names", &self.names)];
        if let Some((name, _)) = lists.iter().find(|(_, l)| l.is_empty()) {
            return Err(ConfigError::EmptyList(name));
        }
        for (name, value) in [("page", &self.page), ("stills", &self.stills)] {
            if !is_relative_plain(value) || value.contains(SEP) {
                return Err(ConfigError::NotPlain(name));
            }
        }
        if !is_relative_plain(&self.dir) {
            return Err(ConfigError::NotRelative("dir"));
        }
        if self.wait_s == 0 {
            return Err(ConfigError::ZeroValue("wait_s"));
        }
        if self.at_once == 0 {
            return Err(ConfigError::ZeroValue("at_once"));
        }
        Ok(())
    }

    /// The first browser there is, by its places and then by its names in the folders of `path`.
    pub(super) fn find(
        &self,
        env: impl Fn(&str) -> Option<String>,
        path: impl Iterator<Item = PathBuf>,
        there: impl Fn(&Path) -> bool,
    ) -> Option<PathBuf> {
        let placed = self.places.iter().filter_map(|place| named(place, &env));
        let folders: Vec<PathBuf> = path.collect();
        let by_name = self
            .names
            .iter()
            .flat_map(|name| folders.iter().map(move |folder| folder.join(name)));
        placed.chain(by_name).find(|file| there(file))
    }
}

/// `place` with its environment variable filled in; `None` when that one is not set.
fn named(place: &str, env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let Some((name, rest)) = place
        .strip_prefix(NAMED[0])
        .and_then(|p| p.split_once(NAMED[1]))
    else {
        return Some(place.into());
    };
    env(name).map(|folder| PathBuf::from(folder + rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::config::tests::shipped;

    fn find(folder: Option<&str>, file: &str) -> Option<PathBuf> {
        let mut config = shipped().browser;
        config.places = vec!["{HOME}/edge.exe".into(), "/apps/chrome".into()];
        config.names = vec!["chrome".into(), "chromium".into()];
        let env = |name: &str| folder.filter(|_| name == "HOME").map(str::to_owned);
        let path = ["/a", "/b"].map(PathBuf::from);
        let there = |f: &Path| f.to_string_lossy().replace('\\', "/") == file;
        config.find(env, path.into_iter(), there)
    }

    #[test]
    fn a_browser_is_found_by_its_place_first_and_then_by_its_name() {
        let is = |found: Option<PathBuf>, file: &str| {
            assert_eq!(found.unwrap().to_string_lossy().replace('\\', "/"), file);
        };
        is(find(Some("/home"), "/home/edge.exe"), "/home/edge.exe");
        is(find(None, "/apps/chrome"), "/apps/chrome");
        is(find(None, "/b/chromium"), "/b/chromium");
        assert_eq!(find(None, "/home/edge.exe"), None);
        assert_eq!(find(None, "/c/chrome"), None);
    }

    #[test]
    fn a_table_that_cannot_serve_is_refused() {
        let broken: [fn(&mut BrowserConfig); 8] = [
            |c| c.places.clear(),
            |c| c.names.clear(),
            |c| c.page = "a/b.html".into(),
            |c| c.page.clear(),
            |c| c.stills = "a/b".into(),
            |c| c.dir = "../x".into(),
            |c| c.wait_s = 0,
            |c| c.at_once = 0,
        ];
        for (n, change) in broken.iter().enumerate() {
            let mut config = shipped().browser;
            assert_eq!(config.validate(), Ok(()));
            change(&mut config);
            assert!(config.validate().is_err(), "change {n}");
        }
    }
}
