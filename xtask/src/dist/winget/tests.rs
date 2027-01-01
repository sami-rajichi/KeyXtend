//! Tests of winget's listing files, from the real tables, the sample facts and a small fake installer.

use super::*;
use crate::dist::config::tests::shipped;
use crate::dist::facts::tests::sample;
use crate::dist::version::tests::program;
use crate::dist::winget::listing::SWITCH;
use crate::test_support::TempDir;

mod checks;

/// The test version, the installer's name at it, and how Inno pads its version texts.
const VERSION: &str = "0.9.11-test";
const SETUP: &str = "KeyXtend-Setup-0.9.11-test.exe";
const PAD: usize = 40;
const COPYRIGHT: &str = "Copyright (c) 2026 sami-rajichi. All rights reserved.";
/// What each file's first line starts with.
const HEAD: &str = "# yaml-language-server: $schema=https://aka.ms/winget-manifest.";

/// The real table and texts, read for the shipped languages.
fn real() -> (Listing, Texts) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let config = shipped();
    let dir = paths::join_rel(root, &config.windows.winget);
    listing::read(&dir, &config.languages).unwrap()
}

/// A small installer whose version facts say `version`, padded as Inno pads them.
fn setup(version: &str) -> Vec<u8> {
    program(&format!("{version}{}", " ".repeat(PAD)), 256)
}

/// The files made from `listing`, `texts` and an installer stamped `version`.
fn made_with(listing: &Listing, texts: &Texts, version: &str) -> Result<Made, DistError> {
    let (facts, config) = (sample(), shipped());
    let inputs = Inputs {
        facts: &facts,
        config: &config,
        listing,
        texts,
        copyright: COPYRIGHT,
    };
    make(&inputs, SETUP, &setup(version))
}

/// The real tables' files for an installer stamped `version`.
fn made(version: &str) -> Result<Made, DistError> {
    let (listing, texts) = real();
    made_with(&listing, &texts, version)
}

/// The text of the made file named `name`.
fn body<'a>(made: &'a Made, name: &str) -> &'a str {
    let file = made.files.iter().find(|(p, _)| p.ends_with(name));
    &file.unwrap_or_else(|| panic!("{name} was not made")).1
}

#[test]
fn the_shipped_listing_reads_and_checks() {
    let (listing, texts) = real();
    assert_eq!(listing.identifier, "SamiRajichi.KeyXtend");
    let langs: Vec<&str> = texts.keys().map(String::as_str).collect();
    assert_eq!(langs, ["ar", "en", "fr"]);
}

#[test]
fn the_version_address_and_fingerprint_come_from_the_workspace_and_the_installer() {
    let made = made(VERSION).unwrap();
    let file = body(&made, "SamiRajichi.KeyXtend.installer.yaml");
    let hash = crate::dist::sha256(&setup(VERSION)).to_uppercase();
    for line in [
        "PackageVersion: \"0.9.11-test\"".to_owned(),
        "  InstallerUrl: \"https://github.com/sami-rajichi/KeyXtend/releases/download/v0.9.11-test/KeyXtend-Setup-0.9.11-test.exe\"".into(),
        format!("  InstallerSha256: \"{hash}\""),
        "- Architecture: \"x64\"".into(),
        "ProductCode: \"{D3A62547-AA4E-4CBE-BC42-0E80A7A02366}_is1\"".into(),
        "MinimumOSVersion: \"10.0.17763\"".into(),
        "InstallerType: \"inno\"".into(),
        "Scope: \"machine\"".into(),
        "ElevationRequirement: \"elevatesSelf\"".into(),
        "UpgradeBehavior: \"install\"".into(),
        "ManifestVersion: \"1.28.0\"".into(),
    ] {
        assert!(file.lines().any(|l| l == line), "{line}\n{file}");
    }
    assert!(
        !file.contains("/FULLPOWERS") && !file.contains("InstallerSwitches"),
        "{file}"
    );
}

#[test]
fn the_files_lie_where_winget_pkgs_keeps_them() {
    let made = made(VERSION).unwrap();
    let folder: PathBuf = [
        "winget",
        "manifests",
        "s",
        "SamiRajichi",
        "KeyXtend",
        VERSION,
    ]
    .iter()
    .collect();
    assert_eq!(made.folder, folder);
    let names: Vec<String> = made
        .files
        .iter()
        .map(|(p, _)| paths::text(p.strip_prefix(&folder).unwrap()))
        .collect();
    let want = [
        "SamiRajichi.KeyXtend.yaml",
        "SamiRajichi.KeyXtend.installer.yaml",
        "SamiRajichi.KeyXtend.locale.en-US.yaml",
        "SamiRajichi.KeyXtend.locale.fr-FR.yaml",
        "SamiRajichi.KeyXtend.locale.ar-SA.yaml",
    ];
    assert_eq!(names, want);
    assert!(body(&made, want[0]).contains("DefaultLocale: \"en-US\""));
}

#[test]
fn every_locale_speaks_its_language_and_names_its_agreement() {
    let made = made(VERSION).unwrap();
    let page = "https://github.com/sami-rajichi/KeyXtend/blob/v0.9.11-test/packaging/agreement";
    for (locale, lang, kind, word) in [
        ("en-US", "en", "defaultLocale", "simple way"),
        ("fr-FR", "fr", "locale", "manière simple"),
        ("ar-SA", "ar", "locale", "الكمبيوتر"),
    ] {
        let file = body(&made, &format!("SamiRajichi.KeyXtend.locale.{locale}.yaml"));
        for line in [
            format!("PackageLocale: \"{locale}\""),
            format!("LicenseUrl: \"{page}/{lang}.md\""),
            format!("ManifestType: \"{kind}\""),
        ] {
            assert!(file.lines().any(|l| l == line), "{line}\n{file}");
        }
        // winget reads each file's type from its first line too, in the same letter case.
        let head = format!("{HEAD}{kind}.1.28.0.schema.json");
        assert_eq!(file.lines().next(), Some(head.as_str()));
        let text = file
            .lines()
            .find(|l| l.starts_with("Description:"))
            .unwrap();
        for part in [
            word,
            "winget install --id SamiRajichi.KeyXtend --interactive",
            "winget install --id SamiRajichi.KeyXtend --custom /FULLPOWERS",
            "winget upgrade --interactive",
        ] {
            assert!(text.contains(part), "{lang}: {part}");
        }
        assert!(!file.contains(ID) && !file.contains(SWITCH), "{file}");
    }
}

#[test]
fn the_default_locale_names_the_maker_and_the_pages() {
    let made = made(VERSION).unwrap();
    let file = body(&made, "SamiRajichi.KeyXtend.locale.en-US.yaml");
    for line in [
        "Publisher: \"Sami Rajichi\"",
        "Author: \"Sami Rajichi\"",
        "PackageName: \"KeyXtend\"",
        "PublisherUrl: \"https://github.com/sami-rajichi\"",
        "PrivacyUrl: \"https://github.com/sami-rajichi/KeyXtend/blob/main/PRIVACY.md\"",
        "PackageUrl: \"https://github.com/sami-rajichi/KeyXtend\"",
        "Moniker: \"keyxtend\"",
        "ReleaseNotesUrl: \"https://github.com/sami-rajichi/KeyXtend/releases/tag/v0.9.11-test\"",
        "Copyright: \"Copyright (c) 2026 sami-rajichi. All rights reserved.\"",
    ] {
        assert!(file.lines().any(|l| l == line), "{line}\n{file}");
    }
}

#[test]
fn an_installer_of_another_version_or_none_is_refused() {
    let want = VERSION.to_owned();
    let got = made("0.9.10-test").map(|_| ());
    let other = Some("0.9.10-test".to_owned());
    assert_eq!(
        got,
        Err(DistError::Installer {
            want: want.clone(),
            got: other
        })
    );
    let (listing, texts) = real();
    let (facts, config) = (sample(), shipped());
    let inputs = Inputs {
        facts: &facts,
        config: &config,
        listing: &listing,
        texts: &texts,
        copyright: COPYRIGHT,
    };
    let got = make(&inputs, SETUP, b"no version here").map(|_| ());
    assert_eq!(got, Err(DistError::Installer { want, got: None }));
}

#[test]
fn a_missing_installer_is_named() {
    let dir = TempDir::new("winget-missing");
    let got = installer(&dir.path().join(SETUP));
    assert!(
        matches!(got, Err(DistError::Missing(ref f)) if f.ends_with(SETUP)),
        "{got:?}"
    );
}
