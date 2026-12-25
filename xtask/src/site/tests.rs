//! Tests of the whole builder on a small site of its own: what it makes, and each thing that stops it.

mod colours;
mod drawings;
mod escapes;
mod later;
mod left;
mod made;
mod marks;
mod never;
mod notices;
mod offers;
mod outside;
mod personal;
mod pictures;
mod places;
mod shortcuts;
mod shots;
mod sounds;
mod templates;
mod tested;
mod texts;
mod ways;

use std::path::PathBuf;

use super::address::{REPOSITORY, WEBSITE};
use super::config::SiteConfig;
use super::facts::Project;
use super::make::{self, Job};
use super::offers::{Offers, Part};
use super::shots::Need;
use crate::devtools::paths::{SEP, join_rel};
use crate::devtools::stage::Host;
use crate::dist::Download;
use crate::test_support::TempDir;

const LANGS: [&str; 3] = ["en", "fr", "ar"];
/// The small site's own name for each language, which gives its direction, and a word that starts every text of it.
const NAMES: [&str; 3] = ["English", "Français", "العربية"];
const FIRST: [&str; 3] = ["", "Le ", "ال "];
const SHELL: &str = "<!DOCTYPE html>\n<html lang=\"{{ $lang }}\">\n<head>\n<title>{{ title }}</title>\n</head>\n<body>\n\
    {{ @each }}\n<article id=\"{{ $lang }}\" lang=\"{{ $lang }}\" dir=\"{{ $dir }}\">\n{{ @pages }}\n</article>\n\
    {{ @end }}\n</body>\n</html>\n";
const PAGE: &str = "<h1>{{ title }}</h1>\n<img src=\"{{ @picture dot.svg }}\" alt=\"{{ dot }}\">\n\
    <img src=\"{{ @picture shot.svg }}\" alt=\"{{ dot }}\">\n";
const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
/// The app's words the small settings need.
const WORDS: &str = "num =\n    .decimal = {\".\"}\n    .group = {\",\"}\nset-unit =\n    .seconds = { $count } s\n";
const DEFAULTS: &str = "wait_ms = 1500\n";
const ROWS: &str = "[[rows]]\nkey = \"wait_ms\"\nsection = \"mouse\"\norder = 1\nkind = \"number\"\n\
    unit = \"ms_as_seconds\"\nstep = 100\n";

/// A small site in a folder of its own.
struct Kit {
    dir: TempDir,
    config: SiteConfig,
    /// The test page is made.
    tests: bool,
    /// Which pictures of the app it needs.
    shots: Need,
}

/// The small site's settings.
fn config() -> SiteConfig {
    SiteConfig {
        from: "site".into(),
        out_dir: "out".into(),
        file: "index.html".into(),
        limit_mb: 1,
        pictures: [("dot.svg".to_owned(), "art/dot.svg".to_owned())].into(),
        links: vec![
            REPOSITORY.into(),
            WEBSITE.into(),
            "https://www.example.org/a".into(),
        ],
        settings: vec!["own/{owner}".into()],
        app_texts: "words".into(),
        files: ["exe", "png", "toml"].map(str::to_owned).into(),
        sounds: Vec::new(),
        banned: ["fetch", "import", "cookie"].map(str::to_owned).into(),
        parts: [
            ("winget", "winget get {id}"),
            ("support", "https://example.com/sponsors/{owner}"),
        ]
        .map(|(name, gives)| (name.to_owned(), Part::off(gives)))
        .into(),
        paper: super::config::tests::shipped().paper,
        browser: super::config::tests::shipped().browser,
    }
}

impl Kit {
    /// A site that builds.
    fn new() -> Self {
        let dir = TempDir::new("site");
        let kit = Self {
            dir,
            config: config(),
            tests: false,
            shots: Need::Any,
        };
        kit.put("site/shell.html", SHELL);
        kit.put("site/pages/10-one.html", PAGE);
        kit.put("site/styles/10-a.css", "p { color: red }\n");
        kit.put("site/scripts/10-a.js", "let a = 1;\n");
        kit.put("art/dot.svg", SVG);
        kit.put("own/demo/defaults.toml", DEFAULTS);
        kit.put("own/demo/settings-page.toml", ROWS);
        for lang in LANGS {
            kit.put(&format!("words/{lang}.ftl"), WORDS);
            kit.put(&format!("site/pictures/{lang}/shot.svg"), SVG);
        }
        kit.text("", "");
        kit
    }

    /// Writes `body` as the file `rel`.
    fn put(&self, rel: &str, body: impl AsRef<[u8]>) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    /// Removes the file `rel`.
    fn cut(&self, rel: &str) {
        std::fs::remove_file(self.path(rel)).unwrap();
    }

    fn path(&self, rel: &str) -> PathBuf {
        join_rel(self.dir.path().to_path_buf(), rel)
    }

    /// Writes each language's texts with `more` after them, and the page with `body` after it. Every text of another
    /// language starts with a word of its own, so none counts as left behind.
    fn text(&self, more: &str, body: &str) {
        for ((lang, name), first) in LANGS.iter().zip(NAMES).zip(FIRST) {
            let texts = format!("title = Title {lang}\ndot = A dot\n{more}");
            let texts = texts.replace(" = ", &format!(" = {first}"));
            self.put(
                &format!("site/text/{lang}.ftl"),
                format!("language = {name}\n{texts}"),
            );
        }
        let named = "<p>{{ language }}</p>\n";
        self.put("site/pages/10-one.html", format!("{PAGE}{named}{body}"));
    }

    /// Adds `more` to the app's words in each language.
    fn words(&self, more: &str) {
        for lang in LANGS {
            self.put(&format!("words/{lang}.ftl"), format!("{WORDS}{more}"));
        }
    }

    /// The page, or each fault as it is printed.
    fn make(&self) -> Result<String, Vec<String>> {
        let faults = |f: Vec<_>| f.iter().map(ToString::to_string).collect();
        self.build(|job| make::page(job).unwrap()).map_err(faults)
    }

    /// What `then` makes of the site.
    fn build<T>(&self, then: impl FnOnce(Job) -> T) -> T {
        let project = Project {
            product: "Demo".into(),
            maker: "A Maker".into(),
            version: "1.2.3".into(),
            repository: "https://example.com/demo".into(),
            website: "https://demo.example.com/".into(),
        };
        let download = Download {
            id: "installer",
            host: Host::Windows,
            file: "Demo-1.2.3.exe".into(),
            address: "https://example.com/demo/releases/download/v1.2.3/Demo-1.2.3.exe".into(),
        };
        let command = |lang: &str| (lang.to_owned(), format!("get {lang} | sh"));
        let terms = "https://example.com/demo/blob/v1.2.3/terms";
        let agreement = |lang: &str| (lang.to_owned(), format!("{terms}/{lang}.md"));
        let offers = Offers {
            files: vec![download],
            commands: LANGS.map(command).into(),
            agreements: LANGS.map(agreement).into(),
            parts: self.config.parts.clone(),
        };
        let offers = offers.filled("A.Demo", "https://example.com/maker/demo");
        let languages = LANGS.map(str::to_owned);
        then(Job {
            root: self.dir.path(),
            config: &self.config,
            languages: &languages,
            project,
            offers,
            tests: self.tests,
            shots: self.shots,
        })
    }

    /// Asserts that a fault starts with `at` in the sources' folder and holds `why`.
    #[track_caller]
    fn tells(&self, at: &str, why: &str) {
        let faults = self.make().expect_err("the site must be refused");
        let at = format!("site{SEP}{at}");
        let right = |f: &String| f.starts_with(&at) && f.contains(why);
        assert!(
            faults.iter().any(right),
            "want {at} … {why}, got {faults:#?}"
        );
    }

    /// Asserts that the only faults start with `at` in the sources' folder and hold `why`.
    #[track_caller]
    fn refused(&self, at: &str, why: &str) {
        let faults = self.make().expect_err("the site must be refused");
        let at = format!("site{SEP}{at}");
        let right = |f: &String| f.starts_with(&at) && f.contains(why);
        assert!(
            faults.iter().all(right),
            "want {at} … {why}, got {faults:#?}"
        );
    }
}

/// A site whose page also holds `body`.
fn page(body: &str) -> Kit {
    let kit = Kit::new();
    kit.text("", body);
    kit
}
