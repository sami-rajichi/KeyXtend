//! `cargo xtask dist winget`: winget's listing files for the installer `dist windows` built, in winget-pkgs' tree under
//! the out folder. Its version, address and fingerprint come from the workspace and that file; every fixed value and
//! text comes from the listing's folder (ADR-0109). It never builds the installer.

mod files;
mod listing;
mod yaml;

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use self::files::Values;
use self::listing::{DOT, ID, LOCALE};
pub(super) use self::listing::{Listing, Texts};
use super::config::{DistConfig, TAG};
use super::facts::Facts;
use super::licence::Licence;
use super::{DistError, job, script, sha256, version, windows};
use crate::devtools::{own, paths};

/// What the listing's files are made from, all read before.
pub(super) struct Inputs<'a> {
    pub facts: &'a Facts,
    pub config: &'a DistConfig,
    pub listing: &'a Listing,
    pub texts: &'a Texts,
    /// The licence's copyright line.
    pub copyright: &'a str,
}

/// The made files: their folder and each file with its text, by their path in the out folder.
#[derive(Debug)]
pub(super) struct Made {
    pub folder: PathBuf,
    pub files: Vec<(PathBuf, String)>,
}

/// The name winget knows the app by, from the listing's table.
pub(crate) fn id(root: &Path, config: &DistConfig) -> Result<String, String> {
    let dir = paths::join_rel(root.to_path_buf(), &config.windows.winget);
    Ok(Listing::load(&dir)?.identifier)
}

/// Makes the listing's files of the built installer, and says where they are.
pub(super) fn run() -> Result<(), DistError> {
    let job = job::read()?;
    let dir = paths::join_rel(job.setup.root.clone(), &job.config.windows.winget);
    let (listing, texts) =
        listing::read(&dir, &job.config.languages).map_err(DistError::Listing)?;
    let out = job.setup.path(&job.config.out_dir);
    let name = job::named(&job.config.windows.installer, &job.facts);
    let file = paths::text(&job::ext(&name, windows::EXE));
    let bytes = installer(&out.join(&file))?;
    let licence = Licence::read(&job.json, &job.stage.app)?;
    let inputs = Inputs {
        facts: &job.facts,
        config: &job.config,
        listing: &listing,
        texts: &texts,
        copyright: &licence.copyright,
    };
    let made = make(&inputs, &file, &bytes)?;
    own::add(&out, made.files.iter().map(|(p, _)| p))?;
    std::fs::create_dir_all(out.join(&made.folder))?;
    for (path, text) in &made.files {
        std::fs::write(out.join(path), text)?;
    }
    println!("{}", paths::text(&out.join(&made.folder)));
    Ok(())
}

/// The listing's files for the installer named `file`, once its bytes say the workspace's version.
pub(super) fn make(inputs: &Inputs, file: &str, bytes: &[u8]) -> Result<Made, DistError> {
    let (facts, config, listing) = (inputs.facts, inputs.config, inputs.listing);
    let want = &facts.version.text;
    // Inno pads its version texts with spaces.
    let got = version::stamped(bytes).map(|v| v.trim_end().to_owned());
    if got.as_ref() != Some(want) {
        return Err(DistError::Installer {
            want: want.clone(),
            got,
        });
    }
    let w = &config.windows;
    let arch = listing.arch.get(&w.arch);
    let arch =
        arch.ok_or_else(|| DistError::Listing(format!("winget has no name for {}", w.arch)))?;
    let page = listing.release.replace(TAG, &config.tag(want));
    let values = Values {
        listing,
        version: want,
        product: &facts.product,
        maker: &facts.maker,
        maker_page: &script::maker_page(&facts.repository),
        repository: &facts.repository,
        copyright: inputs.copyright,
        agreement: &script::agreement_page(facts, config),
        release_page: &format!("{}/{page}", facts.repository),
        installer_url: &config.download(&facts.repository, want, file),
        sha256: &sha256(bytes).to_uppercase(),
        product_code: &script::uninstall_name(&w.app_id),
        oldest: &w.oldest,
        arch,
        switch: &w.full_powers,
    };
    write(&values, inputs.texts, &config.languages).map_err(DistError::Listing)
}

/// Each file for `v`, the locales in `languages`' order, the first one the default.
fn write(v: &Values, texts: &Texts, languages: &[String]) -> Result<Made, String> {
    let l = v.listing;
    let first = languages.first().ok_or("no language")?;
    let mut bodies = vec![files::version(v, l.locale(first)?)?, files::installer(v)?];
    for lang in languages {
        let text = texts.get(lang).ok_or(format!("no texts in {lang}"))?;
        bodies.push(files::locale(
            v,
            lang,
            l.locale(lang)?,
            text,
            lang == first,
        )?);
    }
    let names = names(l, v.version, languages)?;
    Ok(Made {
        folder: folder(l, v.version),
        files: names.into_iter().zip(bodies).collect(),
    })
}

/// The path of each file that the workspace at `root` makes for `version`.
pub(super) fn planned(
    root: &Path,
    config: &DistConfig,
    version: &str,
) -> Result<Vec<PathBuf>, DistError> {
    let dir = paths::join_rel(root.to_path_buf(), &config.windows.winget);
    let listing = Listing::load(&dir).map_err(DistError::Listing)?;
    names(&listing, version, &config.languages).map_err(DistError::Listing)
}

/// The path of each file of the listing `l` for `version`: the version's, the installer's, then each language's.
fn names(l: &Listing, version: &str, languages: &[String]) -> Result<Vec<PathBuf>, String> {
    let folder = folder(l, version);
    let name = |pattern: &str, locale: &str| {
        folder.join(pattern.replace(ID, &l.identifier).replace(LOCALE, locale))
    };
    let mut files = vec![name(&l.files.version, ""), name(&l.files.installer, "")];
    for lang in languages {
        files.push(name(&l.files.locale, l.locale(lang)?));
    }
    Ok(files)
}

/// The version's folder in winget-pkgs' tree: the id's first letter in lowercase, each part of the id, the version.
fn folder(listing: &Listing, version: &str) -> PathBuf {
    let first = listing.identifier.chars().next().into_iter();
    let letter: String = first.flat_map(char::to_lowercase).collect();
    let mut path = Path::new(&listing.out).join(&listing.root).join(letter);
    path.extend(listing.identifier.split(DOT));
    path.join(version)
}

/// The built installer at `path`, or the error that names it when it is not there.
fn installer(path: &Path) -> Result<Vec<u8>, DistError> {
    std::fs::read(path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => DistError::Missing(paths::text(path)),
        _ => e.into(),
    })
}

#[cfg(test)]
mod tests;
