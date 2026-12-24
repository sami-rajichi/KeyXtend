//! `cargo xtask sbom`: the list of every part inside the packages of this system, as `CycloneDX`'s JSON, from the sources
//! of the notices (`xtask/src/licences`), so the two never disagree (ADR-0120). The same commit and tools give the same
//! bytes, as no clock, no chance and no name of this machine is in it.

mod parts;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Value, json};

use self::parts::{component, krate, program, whole};
use super::config::{DistConfig, SYSTEM};
use super::facts::Facts;
use super::job::{self, ext, named};
use super::tree::{self, Commit};
use super::{DistError, sha256};
use crate::devtools::stage::{self, Host, StageError};
use crate::devtools::{DevError, own, paths};
use crate::licences::{Crate, Held, Shipped};

/// The list's kind and version, and the ending that tells a program so.
const FORMAT: &str = "CycloneDX";
const SPEC: &str = "1.6";
const EXT: &str = "cdx.json";
/// The workspace's lock file, which holds each crate's fingerprint.
const LOCK: &str = "Cargo.lock";

/// Each crate's fingerprint, by its name and version.
type Sums = BTreeMap<(String, String), String>;

/// What one list is of.
struct About<'a> {
    facts: &'a Facts,
    commit: &'a Commit,
    /// The target the programs are built for, as Rust names it.
    target: &'a str,
}

/// Makes this system's list beside its packages, and says where it is.
pub(super) fn run() -> Result<(), DistError> {
    let job = job::read()?;
    let host = job.stage.host.ok_or(DevError::from(StageError::NoTable))?;
    let (mut held, target) = stage::told()?;
    held.parts.extend(added(&job.config, host));
    let about = About {
        facts: &job.facts,
        commit: &tree::commit(&job.setup.root)?,
        target: &target,
    };
    let sums = sums(&std::fs::read_to_string(job.setup.root.join(LOCK))?);
    let text = sums
        .and_then(|sums| list(&about, &held, &sums))
        .map_err(DistError::Sbom)?;
    let out = job.setup.path(&job.config.out_dir);
    let name = name(&job.config, &job.facts, host);
    own::add(&out, std::iter::once(&name))?;
    std::fs::create_dir_all(&out)?;
    std::fs::write(out.join(&name), text)?;
    println!("{}", paths::text(&out.join(name)));
    Ok(())
}

/// The file name of the list of `host`'s packages.
pub(super) fn name(config: &DistConfig, facts: &Facts, host: Host) -> PathBuf {
    let name = named(&config.release.sbom, facts);
    ext(&name.replace(SYSTEM, host.name()), EXT)
}

/// What `host`'s packages hold beside its stage: the uninstaller that Inno Setup puts in Windows' installer.
fn added(config: &DistConfig, host: Host) -> Option<Shipped> {
    let inno = &config.windows.inno;
    (host == Host::Windows).then(|| Shipped {
        name: inno.notice.part.clone(),
        version: Some(inno.version.clone()),
        licence: inno.notice.licence.clone(),
        source: inno.url.clone(),
        data: false,
        inside: Vec::new(),
    })
}

/// The fingerprint of every crate by others in the lock file's `text`.
fn sums(text: &str) -> Result<Sums, String> {
    #[derive(Deserialize)]
    struct Lock {
        package: Vec<Locked>,
    }
    #[derive(Deserialize)]
    struct Locked {
        name: String,
        version: String,
        checksum: Option<String>,
    }
    let lock: Lock = toml::from_str(text).map_err(|e| format!("{LOCK}: {e}"))?;
    let known = lock.package.into_iter();
    let known = known.filter_map(|p| Some(((p.name, p.version), p.checksum?)));
    Ok(known.collect())
}

/// The list of everything in `held`, whose crates have the fingerprints `sums`.
fn list(about: &About, held: &Held, sums: &Sums) -> Result<String, String> {
    let version = &about.facts.version.text;
    let root = whole(about);
    let mut components = Vec::new();
    let mut needs = vec![(refer(&root), Vec::new())];
    let crates: BTreeSet<&Crate> = held.programs.iter().flat_map(|(_, c)| c).collect();
    for (package, crates) in &held.programs {
        let own = program(package, version);
        needs[0].1.push(refer(&own));
        needs.push((refer(&own), crates.iter().map(parts::purl).collect()));
        components.push(own);
    }
    for part in &held.parts {
        let (own, inside) = component(part);
        needs[0].1.push(refer(&own));
        needs.push((refer(&own), inside.iter().map(refer).collect()));
        components.push(own);
        components.extend(inside);
    }
    for one in crates {
        let sum = sums.get(&(one.name.clone(), one.version.clone()));
        let sum = sum.ok_or_else(|| format!("{LOCK} has no {} {}", one.name, one.version))?;
        components.push(krate(one, sum));
    }
    once(&components)?;
    let depends = needs.into_iter().filter(|(_, on)| !on.is_empty());
    let depends = depends.map(|(of, on)| json!({ "ref": of, "dependsOn": on }));
    let mut list = json!({
        "bomFormat": FORMAT,
        "specVersion": SPEC,
        "version": 1,
        "metadata": parts::metadata(about, &root),
        "components": components,
        "dependencies": depends.collect::<Vec<_>>(),
    });
    list["serialNumber"] = serial(&list).into();
    let text = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    Ok(text + "\n")
}

/// What the list names the `component` by.
fn refer(component: &Value) -> String {
    let name = component[parts::REF].as_str();
    name.unwrap_or_default().to_owned()
}

/// Refuses two components of one name, which a reader could not tell apart.
fn once(components: &[Value]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    match components
        .iter()
        .map(refer)
        .find(|r| !seen.insert(r.clone()))
    {
        Some(twice) => Err(format!("two parts are named {twice}")),
        None => Ok(()),
    }
}

/// The number of `list`, from everything else in it, so only the same list has the same one: a UUID of version 8, which is
/// for numbers made another way than by chance or a clock.
fn serial(list: &Value) -> String {
    let hex = sha256(list.to_string().as_bytes());
    let groups = [
        &hex[..8],
        &hex[8..12],
        &format!("8{}", &hex[13..16]),
        &format!("8{}", &hex[17..20]),
        &hex[20..32],
    ];
    format!("urn:uuid:{}", groups.join("-"))
}

#[cfg(test)]
mod tests;
