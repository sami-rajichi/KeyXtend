//! What the programs say of themselves, from the root manifest's `[workspace.metadata.programs]`, `LICENSE` and the
//! made icons, linked into them as resources. Each program's build script uses it.

use super::res::{self, Entry, Facts};
use std::error::Error;
use std::path::{Path, PathBuf};

/// The root manifest and the licence.
const MANIFEST: &str = "Cargo.toml";
const LICENCE: &str = "LICENSE";
/// The root manifest's keys down to the programs' facts, and to the folder of the Windows icons.
const PROGRAMS: [&str; 3] = ["workspace", "metadata", "programs"];
const ICONS: [&str; 5] = ["workspace", "metadata", "icons", "windows", "out"];
/// The file type of a Windows icon, and the resource file's name.
const ICO: &str = "ico";
const RES: &str = "facts.res";

/// A program's resources, and the files they were made from, whose change makes them again.
pub struct Made {
    pub entries: Vec<Entry>,
    pub from: Vec<PathBuf>,
}

/// Links `program`'s resources into it, through a file in folder `out`.
///
/// # Errors
/// When they cannot be made or written.
#[allow(
    clippy::print_stdout,
    reason = "Cargo reads build-script directives from stdout."
)]
pub fn link(root: &Path, program: &str, version: &str, out: &Path) -> Result<(), Box<dyn Error>> {
    let made = made(root, program, version)?;
    for file in &made.from {
        println!("cargo::rerun-if-changed={}", file.display());
    }
    let file = out.join(RES);
    std::fs::write(&file, res::file(&made.entries)?)?;
    println!("cargo::rustc-link-arg-bins={}", file.display());
    Ok(())
}

/// Makes the resources of `program` at `version` from the files in the repository's folder `root`.
///
/// # Errors
/// When a file does not read, or the manifest lacks a fact.
pub fn made(root: &Path, program: &str, version: &str) -> Result<Made, Box<dyn Error>> {
    let mut from = vec![root.join(MANIFEST), root.join(LICENCE)];
    let manifest: toml::Value = toml::from_str(&std::fs::read_to_string(&from[0])?)?;
    let licence = std::fs::read_to_string(&from[1])?;
    let programs = under(&manifest, &PROGRAMS)?;
    let own = under(programs, &[program])?;
    let folder = root.join(text(&manifest, &ICONS)?);
    let mut icos = Vec::new();
    for name in under(own, &["icons"])?.as_array().into_iter().flatten() {
        let name = name.as_str().ok_or("an icon's name is not a text")?;
        let file = folder.join(name).with_extension(ICO);
        icos.push(std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?);
        from.push(file);
    }
    let facts = Facts {
        product: text(programs, &["product"])?,
        about: text(own, &["about"])?,
        maker: fact(&manifest, "maker")?,
        copyright: copyright(&manifest, &licence)?,
        version,
        program,
    };
    let entries = res::entries(&icos, &facts)?;
    Ok(Made { entries, from })
}

/// The fact `name` in the root `manifest`, as the maker's name, which the About page tells too.
///
/// # Errors
/// When it holds none.
pub fn fact<'a>(manifest: &'a toml::Value, name: &str) -> Result<&'a str, String> {
    text(under(manifest, &PROGRAMS)?, &[name])
}

/// The `licence`'s copyright line: the first that starts with the root `manifest`'s word.
///
/// # Errors
/// When the manifest names no word, or no line starts with it.
pub fn copyright<'a>(manifest: &toml::Value, licence: &'a str) -> Result<&'a str, String> {
    let word = text(under(manifest, &PROGRAMS)?, &["copyright"])?;
    let line = licence.lines().find(|l| l.starts_with(word));
    line.ok_or_else(|| format!("no line of the licence starts with {word}"))
}

/// The value under `keys` of `value`.
fn under<'a>(value: &'a toml::Value, keys: &[&str]) -> Result<&'a toml::Value, String> {
    let found = keys.iter().try_fold(value, |at, key| at.get(key));
    found.ok_or_else(|| format!("the root manifest has no {}", keys.join(".")))
}

/// The text under `keys` of `value`.
fn text<'a>(value: &'a toml::Value, keys: &[&str]) -> Result<&'a str, String> {
    let found = under(value, keys)?.as_str();
    found.ok_or_else(|| format!("the root manifest's {} is not a text", keys.join(".")))
}
