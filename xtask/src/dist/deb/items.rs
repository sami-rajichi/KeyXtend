//! Every file and link of the package, by its path from the system's root.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use kx_platform::LICENCES_DIR;

use super::{Parts, metainfo};
use crate::devtools::paths::SEP;
use crate::dist::app::App;
use crate::dist::fill::{Values, fill, lines, template};
use crate::dist::job;
use crate::dist::portable;
use crate::dist::tree::{Item, What};

/// The name Debian gives a package's licence note.
const NOTE: &str = "copyright";

/// The folder of the notices, by its path in the stage.
pub(super) fn notices(p: &Parts) -> String {
    slashed(&p.os().bin().join(LICENCES_DIR))
}

/// Everything of the package; two things at one place are refused.
pub(super) fn all(p: &Parts, app: &App, values: &Values) -> Result<Vec<Item>, String> {
    let l = p.linux();
    let name = &p.stage.app;
    let mut items = staged(p);
    let program = p.placed(&slashed(&p.os().bin().join(name)));
    items.push(link(format!("{}/{name}", l.command), &program));
    let (place, rule) = &app.rule;
    items.push(made(place.clone(), rule));
    let (file, place, entry) = &app.start;
    let real = p.placed(&format!("{}/{file}", l.autostart));
    items.push(link(place.clone(), &real));
    items.push(made(real, entry));
    let note = fill(&template(p.root, &format!("{}/{NOTE}", l.control))?, values)?;
    items.push(made(format!("{}/{name}/{NOTE}", l.notes), &note));
    let centre = format!("{}/{}", l.centre, metainfo::file(&l.id(&p.facts.product)));
    items.push(made(centre, &metainfo::text(p, values)?));
    let dir = notices(p);
    for (name, text) in job::agreements(p.root, p.config)? {
        items.push(made(p.placed(&format!("{dir}/{name}")), &text));
    }
    let mut places = BTreeSet::new();
    match items.iter().find(|i| !places.insert(&i.at)) {
        Some(twice) => Err(format!("two things at {}", twice.at)),
        None => Ok(items),
    }
}

/// The staged files: what desktops read where they look for it, and the rest in the package's own folder.
fn staged(p: &Parts) -> Vec<Item> {
    let desktop = p.os().desktop.iter();
    let desktop: BTreeSet<PathBuf> = desktop
        .flat_map(|d| d.plan(Path::new("")))
        .map(|c| c.to)
        .collect();
    let programs = job::programs(p.stage, p.os());
    let one = |file: &PathBuf| Item {
        at: if desktop.contains(file) {
            format!("{}/{}", p.linux().share, slashed(file))
        } else {
            p.placed(&slashed(file))
        },
        what: What::File {
            from: p.folder.join(file),
            runs: programs.contains(file),
        },
    };
    p.files.iter().map(one).collect()
}

/// The made text `text` at `at`.
fn made(at: String, text: &str) -> Item {
    Item {
        at,
        what: What::Text(lines(text)),
    }
}

/// A link at `at` to the package's own `place`.
fn link(at: String, place: &str) -> Item {
    Item {
        at,
        what: What::Link(format!("{SEP}{place}")),
    }
}

/// The relative `path` with Linux's separators.
fn slashed(path: &Path) -> String {
    portable::name(&[], path)
}
