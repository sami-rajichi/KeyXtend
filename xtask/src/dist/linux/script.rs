//! The one command's script, from its template: every name, address, folder and SHA-256 in it comes from the workspace's
//! tables, the app's own ones, or the made files.

use std::collections::BTreeMap;
use std::path::Path;

use kx_platform::APP_DIR_NAME;

use super::{Parts, words};
use crate::devtools::paths::{self, SEP};
use crate::dist::app::{App, Own, ends};
use crate::dist::config::DistConfig;
use crate::dist::deb;
use crate::dist::fill::{Values, fill, template};
use crate::dist::{DistError, sha256};

/// The only web addresses the script may hold.
const HTTPS: &str = "https://";
/// The bytes of a KiB, in which the script counts free space.
const KIB: u64 = 1024;
/// What parts a case's words in the shell.
const OR: &str = " | ";

/// A file the script brings.
#[derive(Debug, Clone, Default)]
pub(super) struct Brought {
    name: String,
    sum: String,
    /// Its bytes.
    size: u64,
    /// The KiB of free space it needs, itself and once opened.
    room: u64,
}

impl Brought {
    /// The made `file`, which takes `opened` KiB more once opened.
    pub(super) fn read(file: &Path, opened: u64) -> Result<Self, DistError> {
        let bytes = std::fs::read(file)?;
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let name = file.file_name().unwrap_or_default();
        Ok(Self {
            name: name.to_string_lossy().into_owned(),
            sum: sha256(&bytes),
            size,
            room: size.div_ceil(KIB) + opened,
        })
    }
}

/// The script's text for the files `brought`, the package and the folder's archive; without them, the copy that stays
/// in the folder, which only removes: no file can hold the SHA-256 of the archive it lies in.
pub(super) fn text(p: &Parts, brought: Option<&[Brought; 2]>) -> Result<String, String> {
    let app = App::read(&p.config.linux.command, &p.stage.app)?;
    let own = Own::read()?;
    let mut values = plain(p, &own)?;
    values.extend(folders(p, &own)?);
    values.extend(files(brought));
    if let Some((name, _)) = values.iter().find(|(_, v)| !quotes(v)) {
        return Err(format!("the value of {name} cannot stand in a script"));
    }
    let udev = &p.config.linux.udev;
    values.insert("unrule", app.unrule(p.root, udev, &p.facts.product)?);
    let texts = template(p.root, &p.install().texts)?;
    let languages = &p.config.languages;
    values.insert(
        "words",
        words::functions(&texts, languages, &sentences(p)?)?,
    );
    values.insert("others", languages.get(1..).unwrap_or_default().join(OR));
    values.insert("ends", ends(p.root)?);
    let parts = p.install().parts.iter();
    let parts: Result<Vec<String>, String> = parts
        .map(|part| fill(&template(p.root, part)?, &values))
        .collect();
    values.insert("parts", parts?.join("\n"));
    fill(&template(p.root, &p.install().script)?, &values)
}

/// The names, addresses and needs, each of one word or address.
fn plain(p: &Parts, own: &Own) -> Result<Values, String> {
    let (l, f) = (&p.config.linux, p.facts);
    let address = p.config.download(&f.repository, &f.version.text, "");
    for web in [&address, &f.website] {
        if !web.starts_with(HTTPS) {
            return Err(format!("{web} is no {HTTPS} address"));
        }
    }
    let packages = p.os().system.get(&l.oldest.lib).and_then(|n| n.first());
    let package = packages.ok_or(format!("{} is off the table", l.oldest.lib))?;
    let first = p.config.languages.first().ok_or("no language")?;
    Ok(Values::from([
        ("product", f.product.clone()),
        ("version", f.version.debian()),
        ("address", address),
        ("website", f.website.clone()),
        ("cpu", p.install().arch.clone()),
        ("glibc", deb::oldest(p.os(), &l.oldest)?.to_owned()),
        ("libc", format!("{package}:{}", l.arch)),
        ("wait", p.install().wait_s.to_string()),
        ("stall", p.install().stall_s.to_string()),
        ("tries", p.install().tries.to_string()),
        ("pause", p.install().pause_s.to_string()),
        ("hold", p.install().hold_s.to_string()),
        ("app", p.stage.app.clone()),
        ("first", first.clone()),
        ("off", own.off.clone()),
    ]))
}

/// Where everything lies in the folder and in the person's home.
fn folders(p: &Parts, own: &Own) -> Result<Values, String> {
    let (l, install) = (&p.config.linux, p.install());
    let layout = p.os().layout.as_ref().ok_or("the stage has no layout")?;
    let desktop = p.os().desktop.as_ref().ok_or("the stage has no icons")?;
    let (share, icons) = desktop.icons.split_once(SEP).ok_or("icons off a folder")?;
    if desktop.entries.split_once(SEP).map(|(s, _)| s) != Some(share) {
        return Err("the icons and the menu entries lie apart".into());
    }
    Ok(Values::from([
        ("root", format!("{}/{}", install.home, l.root)),
        ("commands", install.commands.clone()),
        ("bin", layout.bin.clone()),
        ("plugins", layout.plugins.clone()),
        ("share", share.to_owned()),
        ("icons", icons.to_owned()),
        ("kept", own.kept.clone()),
        ("data", APP_DIR_NAME.to_owned()),
        ("data_var", own.data.0.clone()),
        ("data_home", own.data.1.clone()),
        ("config_var", own.config.0.clone()),
        ("config_home", own.config.1.clone()),
        ("entry", own.entry.clone()),
        ("rule", own.rule.clone()),
    ]))
}

/// The two files' names, sums, sizes and needs, all empty in the kept copy.
fn files(brought: Option<&[Brought; 2]>) -> Values {
    let marks = [
        [
            "package_file",
            "package_sum",
            "package_size",
            "package_room",
        ],
        ["folder_file", "folder_sum", "folder_size", "folder_room"],
    ];
    let mut values = Values::new();
    for (n, [name, sum, size, room]) in marks.into_iter().enumerate() {
        let file = brought.map_or_else(Brought::default, |b| b[n].clone());
        values.insert(name, file.name);
        values.insert(sum, file.sum);
        values.insert(size, file.size.to_string());
        values.insert(room, file.room.to_string());
    }
    values
}

/// What a person copies from the `website` in each language to install the program `app`: its script lies there.
pub(crate) fn commands(
    root: &Path,
    config: &DistConfig,
    app: &str,
    website: &str,
) -> Result<BTreeMap<String, String>, String> {
    let install = &config.linux.install;
    let texts = template(root, &install.texts)?;
    let address = format!("{website}{}", paths::text(&install.file()));
    let command = |lang: &String| {
        let failed = words::failed(&texts, lang)?;
        Ok((lang.clone(), install.command(&address, app, &failed)))
    };
    config.languages.iter().map(command).collect()
}

/// What a sentence may name.
fn sentences(p: &Parts) -> Result<Values, String> {
    let base = p.os().base.as_ref().ok_or("the stage has no base")?;
    let glibc = deb::oldest(p.os(), &p.config.linux.oldest)?;
    Ok(Values::from([
        ("version", p.facts.version.text.clone()),
        ("glibc", glibc.to_owned()),
        ("system", base.name.clone()),
    ]))
}

/// True for a text that single quotes keep whole in the shell.
fn quotes(value: &str) -> bool {
    !value.contains(|c: char| c == '\'' || c.is_control())
}
