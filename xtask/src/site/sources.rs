//! The site's source files, read once with one kind of line end, so every system builds the same page.

use std::path::{Component, Path};

use super::address::Links;
use super::faults::Faults;
use super::personal;
use super::shots::SHOTS;
use super::texts::Texts;
use super::ways::WAYS;
use crate::devtools::paths::SEP;
use crate::devtools::{DevError, paths};

/// The sources' folders and their files' extensions, and the shell around the pages.
const PAGES: (&str, &str) = ("pages", "html");
const STYLES: (&str, &str) = ("styles", "css");
const SCRIPTS: (&str, &str) = ("scripts", "js");
const TEXT: (&str, &str) = ("text", "ftl");
const TESTS: (&str, &str) = ("tests", "js");
pub(super) const PICTURES: &str = "pictures";
const SHELL: &str = "shell.html";
/// The mark some editors start a file with.
const BYTE_ORDER: char = '\u{feff}';

/// One text file, by its path under the workspace root.
#[derive(Debug, Clone, Default)]
pub(super) struct File {
    pub name: String,
    pub body: String,
}

/// The sources, each kind in the order of its files' names.
#[derive(Debug, Default)]
pub(super) struct Sources {
    pub shell: File,
    pub pages: Vec<File>,
    pub styles: Vec<File>,
    pub scripts: Vec<File>,
    /// The scripts of the test page alone.
    pub tests: Vec<File>,
    /// One per language, in the languages' order.
    pub texts: Vec<Texts>,
    /// The table of the app's pictures, and that of the pages its names lead to; either may be missing.
    pub shots: File,
    pub ways: File,
    /// The names of the files among the pictures.
    pub pictures: Vec<String>,
}

/// `path` with `/` between its parts, on every system.
pub(super) fn slashed(path: &Path) -> String {
    let parts = path.components().filter_map(|c| match c {
        Component::Normal(part) => Some(part.to_string_lossy()),
        _ => None,
    });
    parts.collect::<Vec<_>>().join(&SEP.to_string())
}

/// The text of `file`, without its byte-order mark and with plain line ends.
pub(super) fn body(file: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("did not read: {e}"))?;
    // A browser reads a lone `\r` as a line end too, and a hash must fit what it reads.
    let text = text.trim_start_matches(BYTE_ORDER).replace("\r\n", "\n");
    Ok(text.replace('\r', "\n"))
}

/// Ends the last line of `joined`, so the next file starts on its own.
pub(super) fn end_line(joined: &mut String) {
    if !joined.is_empty() && !joined.ends_with('\n') {
        joined.push('\n');
    }
}

/// Reads the folder `dir`, called `name` in messages, with a text file for each of `languages`; no file may hold
/// personal data or a web address that `links` does not allow.
pub(super) fn read(
    dir: &Path,
    name: &str,
    languages: &[String],
    links: &Links,
    faults: &mut Faults,
) -> Result<Sources, DevError> {
    let mut found = Sources {
        texts: languages.iter().map(|l| Texts::new(l, true)).collect(),
        ..Sources::default()
    };
    if !dir.is_dir() {
        return Err(DevError::NotAFolder(paths::text(dir)));
    }
    for path in paths::files(dir)? {
        let rel = slashed(&path);
        if let Some(picture) = rel.strip_prefix(&format!("{PICTURES}{SEP}")) {
            found.pictures.push(picture.to_owned());
            continue;
        }
        let name = format!("{name}{SEP}{rel}");
        match body(&dir.join(&path)) {
            Ok(body) => {
                let prose = rel.starts_with(TEXT.0);
                personal::check(&name, &body, prose, links, faults);
                found.sort(&rel, File { name, body }, faults);
            }
            Err(why) => faults.add(name, why),
        }
    }
    found.complete(name, faults);
    Ok(found)
}

impl Sources {
    /// Refuses the sources in the folder `name` without a shell, a page or the texts of a language.
    fn complete(&self, name: &str, faults: &mut Faults) {
        let gone = |rel: &str| format!("{name}{SEP}{rel}");
        if self.shell.name.is_empty() {
            faults.add(gone(SHELL), "is missing");
        }
        if self.pages.is_empty() {
            faults.add(gone(PAGES.0), "holds no page");
        }
        for texts in self.texts.iter().filter(|t| t.file.is_empty()) {
            faults.add(
                gone(&format!("{}{SEP}{}.{}", TEXT.0, texts.lang, TEXT.1)),
                "is missing",
            );
        }
    }

    /// Puts `file` among its kind, by its path `rel` in the sources; the site has no other files.
    fn sort(&mut self, rel: &str, file: File, faults: &mut Faults) {
        match rel {
            SHELL => return self.shell = file,
            SHOTS => return self.shots = file,
            WAYS => return self.ways = file,
            _ => {}
        }
        let parts = rel.split_once(SEP).and_then(|(folder, rest)| {
            let (stem, ext) = rest.rsplit_once('.')?;
            Some((folder, stem, ext))
        });
        match parts {
            Some((folder, _, ext)) if (folder, ext) == PAGES => self.pages.push(file),
            Some((folder, _, ext)) if (folder, ext) == STYLES => self.styles.push(file),
            Some((folder, _, ext)) if (folder, ext) == SCRIPTS => self.scripts.push(file),
            Some((folder, _, ext)) if (folder, ext) == TESTS => self.tests.push(file),
            Some((folder, stem, ext)) if (folder, ext) == TEXT => {
                match self.texts.iter_mut().find(|t| t.lang == stem) {
                    Some(texts) => texts.add(&file.name, &file.body, faults),
                    None => faults.add(file.name, "is in a language the packages do not speak"),
                }
            }
            _ => faults.add(file.name, "is no file the site is made from"),
        }
    }
}
