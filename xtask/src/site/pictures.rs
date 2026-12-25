//! The page's pictures and fonts, written into it as data addresses. A picture stands once for every language in
//! `pictures/`, or once per language in `pictures/<language>/`, or elsewhere in the project, as the table names it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use kx_theme::Rgba;

use super::address::Links;
use super::faults::Faults;
use super::shots::Look;
use super::{base64, drawing, html, paper, personal, png, sources};
use crate::devtools::paths::SEP;

/// Each kind of file by its extension, what a browser calls it, and the bytes it starts with.
const TYPES: [(&str, &str, &[u8]); 4] = [
    (PNG, "image/png", png::START),
    (SVG, "image/svg+xml", b""),
    ("ttf", "font/ttf", b"\0\x01\0\0"),
    ("woff2", "font/woff2", b"wOF2"),
];
/// The one kind that is text, whose line ends are made the same on every system.
const SVG: &str = "svg";
/// The one kind that can hide something beside its picture.
const PNG: &str = "png";

/// The pictures there are, and those used.
#[derive(Debug, Default)]
pub(super) struct Pictures {
    /// Each file by its name, with the place faults give for it.
    files: BTreeMap<String, (PathBuf, String)>,
    /// The ground the app's pictures are taken on by each lamp.
    grounds: BTreeMap<Look, Rgba>,
    languages: Vec<String>,
    links: Links,
    used: BTreeSet<String>,
}

impl Pictures {
    /// The pictures in `files`, by name, for `languages`, with those of the app on `grounds`.
    pub(super) fn new(
        files: BTreeMap<String, (PathBuf, String)>,
        grounds: &BTreeMap<Look, Rgba>,
        languages: &[String],
        links: &Links,
    ) -> Self {
        Self {
            files,
            grounds: grounds.clone(),
            languages: languages.to_vec(),
            links: links.clone(),
            used: BTreeSet::new(),
        }
    }

    /// The name of the file that `name` stands for in `lang`: its own there once any language has its own.
    fn key(&self, lang: Option<&str>, name: &str) -> Result<String, String> {
        let own = |lang: &str| format!("{lang}{SEP}{name}");
        let some = self
            .languages
            .iter()
            .any(|l| self.files.contains_key(&own(l)));
        if some && lang.is_none() {
            let why =
                "a style takes only pictures for all languages, and each language has its own";
            return Err(format!("{why} {name}"));
        }
        let key = lang.filter(|_| some).map_or_else(|| name.to_owned(), own);
        if some && self.files.contains_key(name) {
            return Err(format!("{name} is there for one language and for all"));
        }
        if !self.files.contains_key(&key) {
            return Err(format!("the picture {key} is missing"));
        }
        Ok(key)
    }

    /// The size in pixels of the PNG called `name`, which stands for all languages.
    pub(super) fn size(&self, name: &str) -> Result<[u32; 2], String> {
        let key = self.key(None, name)?;
        let bytes = std::fs::read(&self.files[&key].0);
        let bytes = bytes.map_err(|e| format!("the picture {name} did not read: {e}"))?;
        png::size(&bytes).ok_or_else(|| format!("the picture {name} is no PNG with a size"))
    }

    /// The data address of the picture `name`, in `lang` if it has its own there.
    pub(super) fn address(
        &mut self,
        lang: Option<&str>,
        name: &str,
        faults: &mut Faults,
    ) -> Result<String, String> {
        let (kind, bytes) = self.read(lang, name, faults)?;
        Ok(data(kind, &bytes))
    }

    /// The data address of the app's picture `name` by the lamp `look`, whose ground lets the page's paper through.
    pub(super) fn on_paper(
        &mut self,
        name: &str,
        look: Look,
        faults: &mut Faults,
    ) -> Result<String, String> {
        let (kind, bytes) = self.read(None, name, faults)?;
        let ground = self.grounds.get(&look);
        let ground = ground.ok_or_else(|| format!("no ground is named for {}", look.key()))?;
        Ok(data(kind, &paper::through(&bytes, *ground)))
    }

    /// What a browser calls the picture `name`, and its bytes, which are fit for a page.
    fn read(
        &mut self,
        lang: Option<&str>,
        name: &str,
        faults: &mut Faults,
    ) -> Result<(&'static str, Vec<u8>), String> {
        let key = self.key(lang, name)?;
        self.used.insert(key.clone());
        let (path, at) = &self.files[&key];
        let ext = path.extension().unwrap_or_default().to_string_lossy();
        let kind = TYPES.iter().find(|(e, ..)| *e == ext);
        let (_, kind, start) = kind.ok_or_else(|| format!("{key} is of no kind the page takes"))?;
        let bytes = if ext == SVG {
            let body = sources::body(path).map_err(|why| format!("the picture {key} {why}"))?;
            personal::check(at, &body, false, &self.links, faults);
            drawing::check(at, &body, faults);
            // Its notes are for whoever draws it, and no reader of the page would see that they are there.
            html::without_comments(&body).into_bytes()
        } else {
            std::fs::read(path).map_err(|e| format!("the picture {key} did not read: {e}"))?
        };
        if !bytes.starts_with(start) {
            faults.add(at, format!("is no {ext}, whatever its name says"));
        } else if ext == PNG
            && let Err(why) = png::check(&bytes)
        {
            faults.add(at, why);
        }
        Ok((kind, bytes))
    }

    /// Refuses each picture that no template or style took, but for those in the folder `spared`.
    pub(super) fn unused(&self, spared: Option<&str>, faults: &mut Faults) {
        let is_spared = |name: &str| spared.is_some_and(|folder| name.starts_with(folder));
        for (name, (_, at)) in &self.files {
            if !self.used.contains(name) && !is_spared(name) {
                faults.add(at, "is used nowhere");
            }
        }
    }
}

/// The address that holds the file `bytes` itself, of the kind a browser calls `kind`.
fn data(kind: &str, bytes: &[u8]) -> String {
    format!("data:{kind};base64,{}", base64::encode(bytes))
}
