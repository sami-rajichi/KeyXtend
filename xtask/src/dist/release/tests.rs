//! Tests of a release's files, tag, notes and newest version, from the real tables and the sample facts.

mod flow;
mod guard;
mod pages;
#[cfg(target_os = "linux")]
mod scripts;

use std::path::Path;

use super::*;
use crate::devtools::stage::Host;
use crate::dist::config::tests::shipped;
use crate::dist::deb::tests::root;
use crate::dist::facts::Facts;
use crate::dist::facts::tests::sample;
use crate::dist::{script, version};
use crate::test_support::TempDir;

#[test]
fn each_file_of_a_release_has_its_name_and_address() {
    let got = downloads(&shipped(), "KeyXtend", "1.2.3", "https://example.com/k");
    let got: Vec<_> = got
        .iter()
        .map(|d| (d.id, d.file.as_str(), d.address.as_str()))
        .collect();
    let base = "https://example.com/k/releases/download/v1.2.3";
    let (exe, zip) = ("KeyXtend-Setup-1.2.3.exe", "KeyXtend-1.2.3-portable.zip");
    let deb = "KeyXtend-1.2.3-amd64.deb";
    let want = [
        ("installer", exe, format!("{base}/{exe}")),
        ("portable", zip, format!("{base}/{zip}")),
        ("deb", deb, format!("{base}/{deb}")),
    ];
    assert_eq!(got, want.each_ref().map(|(i, f, a)| (*i, *f, a.as_str())));
}

/// What the website offers comes from this list, so a card names no file that a release lacks.
#[test]
fn every_file_offered_is_one_its_system_makes() {
    let (config, facts) = (shipped(), facts("1.2.3"));
    let offered = downloads(&config, &facts.product, "1.2.3", &facts.repository);
    for file in offered {
        let made = files::planned(file.host, &root(), &config, &facts).unwrap();
        let name = Path::new(&file.file);
        assert!(made.iter().any(|(_, f)| f == name), "{file:?}");
        let deb = file.host == Host::Linux;
        assert!(!deb || deb::name(&config, &facts) == name, "{file:?}");
    }
}

/// Each lies in the project at the release's own tag, in every language a package speaks.
#[test]
fn each_languages_agreement_has_its_page_at_the_tag() {
    let (config, base) = (shipped(), "https://example.com/k");
    let pages = script::agreements(&config, base, "1.2.3");
    assert_eq!(pages.len(), config.languages.len());
    for lang in &config.languages {
        let file = format!("{}/{lang}.md", config.agreement);
        assert!(root().join(&file).is_file(), "{file}");
        assert_eq!(pages[lang], format!("{base}/blob/v1.2.3/{file}"));
    }
}

#[test]
fn only_the_tag_of_this_very_version_starts_a_release() {
    let (config, version) = (shipped(), version::release("1.0.0").unwrap());
    assert_eq!(named(&config, &version, "v1.0.0"), Ok(()));
    for bad in [
        "", "v1.0", "V1.0.0", "v1.0.0-x", "1.0.0", "v1.0.1", "v1.0.0 ", "vv1.0.0",
    ] {
        let refused = named(&config, &version, bad);
        assert!(matches!(refused, Err(DistError::Tag(_))), "{bad:?}");
    }
    let test = version::release("1.0.0-x").unwrap();
    let refused = named(&config, &test, "v1.0.0-x").unwrap_err();
    assert!(refused.to_string().contains("no version people get"));
}

/// The sample facts at `version`.
fn facts(version: &str) -> Facts {
    Facts {
        version: version::release(version).unwrap(),
        ..sample()
    }
}

#[test]
fn the_newest_versions_file_holds_three_plain_numbers_and_nothing_else() {
    let (name, text) = newest::file(&facts("1.2.3")).unwrap();
    assert_eq!(name, Path::new("newest.json"));
    assert_eq!(text, "{\"version\":\"1.2.3\"}\n");
    assert!(newest::file(&facts("1.2.3-rc.1")).is_err());
}

#[test]
fn the_notes_name_every_download_from_the_tables() {
    let config = shipped();
    let template = fill::template(&root(), &config.release.notes).unwrap();
    let text = notes::text(&template, &config, &facts("1.2.3")).unwrap();
    assert!(text.starts_with("# KeyXtend 1.2.3\n"));
    for said in [
        "## Windows",
        "## Linux",
        "KeyXtend-Setup-1.2.3.exe",
        "KeyXtend-1.2.3-portable.zip",
        "KeyXtend-1.2.3-amd64.deb",
        "KeyXtend-1.2.3-x86_64.tar.xz",
        "https://sami-rajichi.github.io/KeyXtend/",
        "/blob/v1.2.3/CHANGELOG.md",
        "gh attestation verify <file> --repo sami-rajichi/KeyXtend\n",
        "blue warning",
        "you accept [the user agreement](https://github.com/sami-rajichi/KeyXtend/blob/v1.2.3/packaging/agreement/en.md).",
    ] {
        assert!(text.contains(said), "{said}");
    }
    // Every name of ours in the template is a value of the tables.
    for typed in ["KeyXtend", "sami-rajichi", ".exe", ".deb"] {
        assert!(!template.contains(typed), "{typed}");
    }
    assert!(notes::text("no title", &config, &facts("1.2.3")).is_err());
}

#[test]
fn each_system_gives_its_files_by_the_tables() {
    let files = |host| {
        let made = files::planned(host, &root(), &shipped(), &facts("1.2.3")).unwrap();
        let shown = made.into_iter().map(|(group, file)| {
            let file = crate::devtools::paths::text(&file).replace('\\', "/");
            format!("{group:?} {file}")
        });
        shown.collect::<Vec<_>>()
    };
    let winget = "Kept winget/manifests/s/SamiRajichi/KeyXtend/1.2.3/SamiRajichi.KeyXtend";
    let windows = [
        "Packages KeyXtend-Setup-1.2.3.exe",
        "Packages KeyXtend-1.2.3-portable.zip",
        &format!("{winget}.yaml"),
        &format!("{winget}.installer.yaml"),
        &format!("{winget}.locale.en-US.yaml"),
        &format!("{winget}.locale.fr-FR.yaml"),
        &format!("{winget}.locale.ar-SA.yaml"),
        "Sbom KeyXtend-1.2.3-windows-sbom.cdx.json",
    ];
    assert_eq!(files(Host::Windows), windows);
    let linux = [
        "Packages KeyXtend-1.2.3-amd64.deb",
        "Packages KeyXtend-1.2.3-x86_64.tar.xz",
        "Kept install.sh",
        "Sbom KeyXtend-1.2.3-linux-sbom.cdx.json",
    ];
    assert_eq!(files(Host::Linux), linux);
}

#[test]
fn the_fingerprints_read_as_sha256sum_writes_them() {
    let dir = TempDir::new("release-sums");
    let place = Path::new("linux").join("packages").join("a.deb");
    std::fs::create_dir_all(dir.path().join("linux").join("packages")).unwrap();
    std::fs::write(dir.path().join(&place), "abc").unwrap();
    let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let list = files::list(dir.path(), &[place]).unwrap();
    assert_eq!(list, format!("{sum}  linux/packages/a.deb\n"));
}
