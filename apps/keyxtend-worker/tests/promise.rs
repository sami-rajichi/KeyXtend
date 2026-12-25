//! SECURITY.md's list of what leaves the PC, and the README's few words on it: each job the security note's table lets on
//! the network has its line in the list and its words in the README, and so has Translate. The list also has each
//! translate site and all that goes out another way. The hosts of `models.toml` and `news.toml` and the modules that
//! open links are held too. Not held: the hosts of the cloud services (`services.toml`, `services-own.toml`), and
//! whether a line's words are right.
#![allow(clippy::unwrap_used, reason = "a failed read should fail the test")]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use toml::Table;

/// The workspace's root, from this crate.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
/// The page with the whole list, and the one that says it in a few words and leads there.
const PAGE: &str = "SECURITY.md";
const README: &str = "README.md";
const WHOLE: &str = "](SECURITY.md#what-leaves-your-pc)";
/// The heading over it in each page, and what starts the next one.
const LIST: &str = "\n## What leaves your PC\n";
const NEXT: &str = "\n## ";
/// The table of what each job may do, and the start and end of a network job's name there.
const NOTE: &str = "docs/security/keyxtend-worker.md";
const ROW: (&str, &str) = ("| The network (", " job)");
/// The network crate, as this program's files name it.
const NET: &str = "kx_platform_net";
/// The module that makes the client each of the jobs below is given.
const CLIENT: &str = "client";
/// Each job that may reach the network, by its name in the table and its module, with the start of its line in the list
/// and the README's words for it.
const JOBS: [(&str, &str, &str, &str); 3] = [
    ("fetch", "fetch", "- **Voice models:**", "a voice model"),
    (
        "speech-net",
        "net",
        "- **Cloud voice typing:**",
        "your voice",
    ),
    ("news", "news", "- **New versions:**", "new versions"),
];
/// The start of the line for the text handed to the browser, the README's words for it, and the table of the sites it
/// goes to.
const TRANSLATE: &str = "- **Translate:**";
const TRANSLATED: &str = "a text you translate";
const SITES: &str = "crates/kx-mod-selection/sites.toml";
/// The starts of the lines for what goes out with no job of ours: by the browser, by Windows and by a cloud's program.
const OTHERS: [&str; 3] = [
    "- **Web pages:**",
    "- **A snip you copy:**",
    "- **Your backup and the snips you save:**",
];
/// The table of the voice models, the only hosts it may name and whose they are, as the list says it.
const MODELS: &str = "crates/kx-mod-voice/models.toml";
const MODEL_HOSTS: [&str; 2] = ["huggingface.co", ".hf.co"];
const MODELS_AT: &str = "Hugging Face";
/// The table of the new-version look, the start of its addresses and whose they are, as the list says it.
const NEWS: &str = "crates/kx-mod-news/news.toml";
const NEWS_HOST: &str = "https://sami-rajichi.github.io/";
const NEWS_AT: &str = "GitHub";
/// The modules that may open a link in the browser, and how a manifest declares it.
const OPENERS: [&str; 3] = ["kx-mod-news", "kx-mod-selection", "kx-mod-voice"];
const OPENS: &str = "Capability::OpenLink";

/// The text of the file `path`, from the workspace's root.
fn text(path: &str) -> String {
    let text = fs::read_to_string(Path::new(ROOT).join(path)).unwrap();
    text.replace("\r\n", "\n")
}

/// The table at `path`, from the workspace's root.
fn table(path: &str) -> Table {
    text(path).parse().unwrap()
}

/// `page`'s list of what leaves the PC.
fn list(page: &str) -> String {
    let text = text(page);
    let (_, rest) = text
        .split_once(LIST)
        .unwrap_or_else(|| panic!("{page} has its list"));
    rest.split(NEXT).next().unwrap().to_owned()
}

/// True when the file or folder `at` names the network crate outside its tests.
fn names_net(at: &Path) -> bool {
    if at.file_stem() == Some(OsStr::new("tests")) {
        return false;
    }
    if at.is_dir() {
        let mut parts = fs::read_dir(at).unwrap();
        return parts.any(|e| names_net(&e.unwrap().path()));
    }
    fs::read_to_string(at).unwrap().contains(NET)
}

#[test]
fn each_network_job_of_the_table_is_known_here() {
    let note = text(NOTE);
    let rows = note.lines().filter_map(|l| l.strip_prefix(ROW.0));
    let listed: BTreeSet<&str> = rows.map(|l| l.split_once(ROW.1).unwrap().0).collect();
    let known = JOBS.iter().map(|(job, ..)| *job).collect();
    assert_eq!(
        listed, known,
        "a new job needs its line in the list and its words in the README"
    );
}

#[test]
fn no_other_part_names_the_network_crate() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let parts = fs::read_dir(src).unwrap().map(|e| e.unwrap().path());
    let found: BTreeSet<String> = parts
        .filter(|p| names_net(p))
        .map(|p| p.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect();
    let known = JOBS.iter().map(|(_, module, ..)| *module).chain([CLIENT]);
    assert_eq!(
        found,
        known.map(str::to_owned).collect(),
        "a new job needs its row in the table"
    );
}

#[test]
fn the_tables_name_no_host_the_list_does_not() {
    let models = table(MODELS);
    for model in models["models"].as_array().unwrap() {
        for host in model["hosts"].as_array().unwrap() {
            assert!(MODEL_HOSTS.contains(&host.as_str().unwrap()), "{host}");
        }
    }
    let news = table(NEWS);
    for link in ["address", "page"] {
        let link = news[link].as_str().unwrap();
        assert!(link.starts_with(NEWS_HOST), "{link}");
    }
}

#[test]
fn no_other_module_opens_a_link() {
    let crates = fs::read_dir(Path::new(ROOT).join("crates")).unwrap();
    let opens = |at: &Path| {
        let manifest = fs::read_to_string(at.join("src/manifest.rs"));
        manifest.is_ok_and(|m| m.contains(OPENS))
    };
    let found: BTreeSet<String> = crates
        .map(|e| e.unwrap().path())
        .filter(|at| opens(at))
        .map(|at| at.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    let known = OPENERS.map(str::to_owned).into();
    assert_eq!(found, known, "what it opens needs its line in the list");
}

#[test]
fn the_list_tells_everything_that_may_leave_the_pc() {
    let list = list(PAGE);
    let line = |start: &str| {
        let line = list.lines().find(|l| l.starts_with(start));
        line.unwrap_or_else(|| panic!("{start}"))
    };
    for start in OTHERS.into_iter().chain([TRANSLATE]) {
        line(start);
    }
    let [models, _, news] = JOBS.map(|(_, _, start, _)| line(start));
    assert!(models.contains(MODELS_AT) && news.contains(NEWS_AT));
    let sites = table(SITES);
    for site in sites["sites"].as_array().unwrap() {
        let name = site["name"].as_str().unwrap();
        assert!(list.contains(name), "{name}");
    }
}

#[test]
fn the_readme_names_each_of_our_own_ways_out_and_leads_to_the_list() {
    let brief = list(README);
    for words in JOBS
        .map(|(.., words)| words)
        .into_iter()
        .chain([TRANSLATED, WHOLE])
    {
        assert!(brief.contains(words), "{words}");
    }
}
