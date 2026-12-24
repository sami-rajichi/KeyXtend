//! The project's licence file, as the app's package names it, and its copyright line.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::DistError;
use crate::devtools::paths;

/// The parts of `cargo metadata` JSON that name a package's licence file and its copyright line's first word.
#[derive(Deserialize)]
struct Raw {
    packages: Vec<RawPackage>,
    metadata: RawMeta,
}

#[derive(Deserialize)]
struct RawMeta {
    programs: RawPrograms,
}

/// `[workspace.metadata.programs]`: the word the licence's copyright line starts with.
#[derive(Deserialize)]
struct RawPrograms {
    copyright: String,
}

#[derive(Deserialize)]
struct RawPackage {
    name: String,
    manifest_path: PathBuf,
    license_file: Option<String>,
}

/// The licence, as the packages tell it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Licence {
    /// The whole file.
    pub text: String,
    /// Its copyright line.
    pub copyright: String,
}

impl Licence {
    /// The licence of package `app` in `json`.
    pub(super) fn read(json: &str, app: &str) -> Result<Self, DistError> {
        let missing = || DistError::Text(format!("the copyright line of {app}'s licence"));
        let raw: Raw = serde_json::from_str(json).map_err(|e| DistError::Text(e.to_string()))?;
        let word = raw.metadata.programs.copyright;
        let package = raw.packages.into_iter().find(|p| p.name == app);
        let package = package.ok_or_else(missing)?;
        let rel = package.license_file.ok_or_else(missing)?;
        let folder = package.manifest_path.parent().unwrap_or(Path::new(""));
        let file = folder.join(rel);
        let text = std::fs::read_to_string(&file)
            .map_err(|e| DistError::Text(format!("{}: {e}", paths::text(&file))))?;
        let line = text.lines().find(|l| l.starts_with(&word));
        let copyright = line.map(str::to_owned).ok_or_else(missing)?;
        Ok(Self { text, copyright })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const COPYRIGHT: &str = "Copyright (c) 2026 sami-rajichi. All rights reserved.";

    #[test]
    fn the_copyright_is_the_licence_line() {
        let dir = TempDir::new("licence");
        std::fs::create_dir_all(dir.path().join("app")).unwrap();
        std::fs::write(
            dir.path().join("LICENSE"),
            format!("Licence\n{COPYRIGHT}\nMore\n"),
        )
        .unwrap();
        let manifest = paths::text(&dir.path().join("app").join("Cargo.toml"));
        let json = |word: &str| {
            let json = serde_json::json!({"packages": [
                {"name": "other", "manifest_path": "x", "license_file": null},
                {"name": "keyxtend", "manifest_path": manifest, "license_file": "../LICENSE"}
            ], "metadata": {"programs": {"copyright": word}}});
            json.to_string()
        };
        let read = Licence::read(&json("Copyright"), "keyxtend").unwrap();
        assert_eq!(read.copyright, COPYRIGHT);
        assert_eq!(read.text, format!("Licence\n{COPYRIGHT}\nMore\n"));
        assert!(Licence::read(&json("Copyright"), "other").is_err());
        assert!(Licence::read(&json("©"), "keyxtend").is_err());
    }

    #[test]
    fn the_shipped_word_starts_the_licences_copyright_line() {
        let manifest: toml::Value = toml::from_str(include_str!("../../../Cargo.toml")).unwrap();
        let word = manifest["workspace"]["metadata"]["programs"]["copyright"].as_str();
        let licence = include_str!("../../../LICENSE");
        assert!(licence.lines().any(|l| l.starts_with(word.unwrap())));
    }
}
