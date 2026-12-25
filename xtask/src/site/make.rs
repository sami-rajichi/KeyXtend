//! Makes the page from the sources: reads them, joins the style and the script, fills the templates in every language,
//! and refuses the whole page on any fault.

use std::collections::BTreeMap;
use std::path::Path;

use super::address::Links;
use super::app::App;
use super::config::SiteConfig;
use super::facts::{Facts, Project};
use super::faults::{self, Fault, Faults};
use super::fill::{Inputs, Own, Template, Writer, Written};
use super::notices;
use super::offers::Offers;
use super::pictures::Pictures;
use super::settings::Settings;
use super::shots::{FOLDER, Need, Shots};
use super::sources::{self, File, PICTURES, Sources};
use super::ways::Ways;
use super::{escape, html, policy, script, sounds, style, texts};
use crate::devtools::DevError;
use crate::devtools::paths::{BYTES_PER_MB, SEP, join_rel, mb};

/// What one build is made from beside the sources.
pub(super) struct Job<'a> {
    pub root: &'a Path,
    pub config: &'a SiteConfig,
    pub languages: &'a [String],
    pub project: Project,
    pub offers: Offers,
    /// Makes the test page: the same page with the scripts of `tests/` after its own.
    pub tests: bool,
    /// Which pictures of the app the page needs.
    pub shots: Need,
}

/// The whole page, or every fault that stops it.
pub(super) fn page(job: Job) -> Result<Result<String, Vec<Fault>>, DevError> {
    let mut faults = Faults::default();
    let at @ (root, config) = (job.root, job.config);
    let dir = join_rel(root.to_path_buf(), &config.from);
    let links = links(&job);
    let found = sources::read(&dir, &config.from, job.languages, &links, &mut faults)?;
    let settings = Settings::new(root, &config.settings);
    let app = App::read(root, &config.app_texts, job.languages, &mut faults)?;
    let facts = Facts::new(job.project, job.offers, &found.texts, settings, app);
    let mut pictures = pictures(&found, job.languages, &links, at, &mut faults);
    let shots = Shots::read(
        &found.shots,
        job.languages,
        &pictures,
        job.shots,
        &mut faults,
    );
    let ways = Ways::read(&found.ways, &mut faults);
    let notices = notices::read(root, config, &mut faults);
    let own = own(at, &found, job.tests, &mut pictures, &mut faults);
    let shell = template(&found.shell, true, &mut faults);
    let read = |p: &File| template(p, false, &mut faults);
    let pages: Vec<_> = found.pages.iter().map(read).collect();
    let inputs = Inputs {
        texts: &found.texts,
        facts: &facts,
        links: &links,
        own: &own,
        shots: &shots,
        ways: &ways,
        notices: &notices,
    };
    let mut writer = Writer::new(inputs, &mut pictures, &mut faults);
    writer.shell(&shell, &pages);
    let made = writer.finish();
    // A page made without the app's pictures leaves those there are alone.
    let spared = shots.without.then_some(FOLDER);
    whole(&found, &made, (&pictures, spared), &ways, &mut faults);
    notices::said(&notices, &made, &mut faults);
    finished(config, &facts, &made.page, &mut faults);
    Ok(faults.or(made.page))
}

/// The web addresses the page may lead to: those of the table, and what it offers.
fn links(job: &Job) -> Links {
    let (config, p) = (job.config, &job.project);
    let links = Links::new(&config.links, &p.repository, &p.website, &config.files);
    links.with(job.offers.addresses())
}

/// Refuses texts that differ between the languages, and whatever of the sources the page `made` does not use.
fn whole(
    found: &Sources,
    made: &Written,
    (pictures, spared): (&Pictures, Option<&str>),
    ways: &Ways,
    faults: &mut Faults,
) {
    texts::check::compare(&found.texts, faults);
    texts::left::behind(&found.texts, faults);
    // A page that stopped halfway leaves much unused, which would hide the fault that stopped it.
    if faults.none() {
        texts::check::unused(&found.texts, &made.texts, faults);
        pictures.unused(spared, faults);
        ways.unused(&made.names, faults);
    }
}

/// Refuses a `page` over the table's limit, and one that holds what a part gives whose switch is off.
fn finished(config: &SiteConfig, facts: &Facts, page: &str, faults: &mut Faults) {
    let at = format!("{}{SEP}{}", config.out_dir, config.file);
    let bytes = u64::try_from(page.len()).unwrap_or(u64::MAX);
    if bytes > config.limit_mb.saturating_mul(BYTES_PER_MB) {
        let (is, most) = (mb(bytes), config.limit_mb);
        faults.add(&at, format!("{is} MB is over the limit of {most} MB"));
    }
    for (part, gives) in facts.waiting() {
        if page.contains(gives) || page.contains(&*escape::text(gives)) {
            let why = format!("holds what the part {part} gives, whose switch is off");
            faults.add(&at, why);
        }
    }
}

/// Every picture by its name: those of the sources, and those the table names elsewhere.
fn pictures(
    found: &Sources,
    languages: &[String],
    links: &Links,
    (root, config): (&Path, &SiteConfig),
    faults: &mut Faults,
) -> Pictures {
    let own = found.pictures.iter().map(|name| {
        let rel = format!("{}{SEP}{PICTURES}{SEP}{name}", config.from);
        (name.clone(), (join_rel(root.to_path_buf(), &rel), rel))
    });
    let mut files: BTreeMap<_, _> = own.collect();
    for (name, rel) in &config.pictures {
        let path = join_rel(root.to_path_buf(), rel);
        if files.insert(name.clone(), (path, rel.clone())).is_some() {
            let why = format!("has the name of another picture, {name}");
            faults.add(rel, why);
        }
    }
    Pictures::new(files, &config.paper, languages, links)
}

/// What the builder puts in the shell itself, with the page's rules.
fn own(
    (root, config): (&Path, &SiteConfig),
    found: &Sources,
    tests: bool,
    pictures: &mut Pictures,
    faults: &mut Faults,
) -> Own {
    let style = style::join(&found.styles, pictures, faults);
    let script = script::join(&found.scripts, &config.banned, faults);
    let mut tested = script::join(&found.tests, &config.banned, faults);
    if !tests {
        tested.clear();
    }
    let rules = policy::of(&style, &[&script, &tested]);
    let element = |name: &str, body: &str| {
        if body.is_empty() {
            return String::new();
        }
        format!("<{name}>{body}</{name}>\n")
    };
    Own {
        head: format!(
            "\n<meta charset=\"utf-8\">\n\
             <meta http-equiv=\"Content-Security-Policy\" content=\"{rules}\">"
        ),
        style: element("style", &style),
        script: sounds::read(root, config, faults)
            + &element("script", &script)
            + &element("script", &tested),
    }
}

/// `file` read as a template, empty after a fault.
fn template(file: &File, shell: bool, faults: &mut Faults) -> Template {
    let tokens = html::read(&file.body).unwrap_or_else(|(line, why)| {
        faults.add(faults::line(&file.name, line), why);
        Vec::new()
    });
    Template {
        name: file.name.clone(),
        tokens,
        shell,
    }
}
