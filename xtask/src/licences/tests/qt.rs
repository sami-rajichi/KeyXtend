//! The parts inside Qt's files, over a made-up list.

use super::super::LicenceError;
use super::super::qt::{List, inside, lists, write};
use super::super::table::{QtRules, Table};
use crate::test_support::TempDir;

/// The project's own rules.
fn rules() -> QtRules {
    Table::load().unwrap().qt
}

/// A list whose Qt Core holds a compressor, which holds another part, and whose Qt Gui holds a part under `licence`.
fn list(licence: &str) -> serde_json::Value {
    let package = |name: &str, licence: &str| {
        serde_json::json!({
            "SPDXID": name, "name": name, "versionInfo": "1.2", "licenseConcluded": licence,
            "copyrightText": format!("(C) {name}\nand others"), "downloadLocation": format!("https://{name}"),
            "comment": format!("\nCMake target name: x\n    Name: The {name}\n    Description: y\n"),
        })
    };
    let relation = |from: &str, kind: &str, to: &str| serde_json::json!({ "spdxElementId": from, "relationshipType": kind, "relatedSpdxElement": to });
    serde_json::json!({
        "packages": [
            package("Core", "LGPL-3.0-only"),
            package("Gui", "LGPL-3.0-only"),
            package("BundledZip", "Zlib"),
            package("BundledZip_Attribution_crc", "LicenseRef-Crc"),
            package("Gui_Attribution_font", licence),
            package("SystemLib", "GPL-2.0-only"),
        ],
        "files": [
            { "SPDXID": "f1", "fileName": "./lib/libQt6Core.so.6.11.2" },
            { "SPDXID": "f2", "fileName": "./bin/Qt6Gui.dll" },
        ],
        "relationships": [
            relation("Core", "CONTAINS", "f1"),
            relation("Gui", "CONTAINS", "f2"),
            relation("Core", "DEPENDS_ON", "BundledZip"),
            relation("Core", "DEPENDS_ON", "SystemLib"),
            relation("BundledZip", "DEPENDS_ON", "BundledZip_Attribution_crc"),
            relation("Gui", "DEPENDS_ON", "Gui_Attribution_font"),
            relation("Gui", "DEPENDS_ON", "DocumentRef-other:Core"),
        ],
        "hasExtractedLicensingInfos": [{ "licenseId": "LicenseRef-Crc", "extractedText": "crc terms" }],
    })
}

/// Qt's file of parts for `files` of that list.
fn written(licence: &str, files: &[&str]) -> Result<String, LicenceError> {
    let list: List = serde_json::from_value(list(licence)).unwrap();
    let mut rules = rules();
    let crc = "LicenseRef-Crc".to_string();
    rules.takes.insert(crc.clone(), vec![crc]);
    let files: Vec<String> = files.iter().map(ToString::to_string).collect();
    write(&[list], &files, &rules, |id| Ok(format!("text of {id}")))
}

#[test]
fn every_part_a_staged_file_holds_is_listed_with_its_texts() {
    let file = written("FTL OR GPL-2.0-only", &["lib/libQt6Core.so.6"]).unwrap();
    for part in [
        "The BundledZip 1.2\n",
        "Licence: Zlib\n",
        "Source: https://BundledZip\n",
        "(C) BundledZip\n",
        "and others\n",
        "The BundledZip_Attribution_crc 1.2\n",
        "text of Zlib",
        "crc terms",
    ] {
        assert!(file.contains(part), "{part} in {file}");
    }
    for other in ["font", "SystemLib", "The Core", "text of FTL"] {
        assert!(!file.contains(other), "{other} in {file}");
    }
}

#[test]
fn the_side_we_take_of_a_choice_is_said_and_its_text_alone_given() {
    let file = written("FTL OR GPL-2.0-only", &["bin/Qt6Gui.dll"]).unwrap();
    assert!(
        file.contains("Licence: FTL OR GPL-2.0-only; we take FTL\n"),
        "{file}"
    );
    assert!(
        file.contains("text of FTL") && !file.contains("text of GPL"),
        "{file}"
    );
}

#[test]
fn a_file_no_list_names_is_refused() {
    let refused = written("MIT", &["bin/Qt6Gui.dll", "bin/Qt6New.dll"]).unwrap_err();
    assert!(refused.to_string().contains("bin/Qt6New.dll"), "{refused}");
}

#[test]
fn a_licence_the_table_does_not_know_is_refused_with_its_part() {
    for licence in ["SSPL-1.0", "NOASSERTION"] {
        let refused = written(licence, &["bin/Qt6Gui.dll"])
            .unwrap_err()
            .to_string();
        assert!(
            refused.contains("font") && refused.contains(licence),
            "{refused}"
        );
    }
}

#[test]
fn the_lists_are_read_from_qts_folder_and_a_qt_without_any_is_refused() {
    let dir = TempDir::new("sbom");
    let none = lists(dir.path(), &rules());
    assert!(none.is_err(), "no folder");
    std::fs::create_dir(dir.path().join("sbom")).unwrap();
    assert!(lists(dir.path(), &rules()).is_err(), "an empty folder");
    let file = dir.path().join("sbom").join("qtbase.spdx.json");
    std::fs::write(&file, list("MIT").to_string()).unwrap();
    std::fs::write(dir.path().join("sbom").join("qtbase.cdx.json"), "{}").unwrap();
    assert_eq!(lists(dir.path(), &rules()).map(|l| l.len()), Ok(1));
    std::fs::write(&file, "{").unwrap();
    assert!(lists(dir.path(), &rules()).is_err(), "a broken list");
}

#[test]
fn the_parts_are_told_with_their_outside_names_and_nothing_unknown() {
    let mut json = list("MIT");
    let zip = &mut json["packages"][2];
    zip["externalRefs"] = serde_json::json!([
        { "referenceType": "purl", "referenceLocator": "pkg:github/zip/zip@v1.2" },
        { "referenceType": "purl", "referenceLocator": "pkg:github/qt/qtbase@1?library_name=BundledZip" },
        { "referenceType": "cpe23Type", "referenceLocator": "cpe:2.3:a:zip:zip:1.2:*:*:*:*:*:*:*" },
    ]);
    json["packages"][3]["versionInfo"] = "unknown".into();
    json["packages"][3]["downloadLocation"] = "NOASSERTION".into();
    let list: List = serde_json::from_value(json).unwrap();
    let files = ["lib/libQt6Core.so.6".to_string()];
    let told = inside(&[list], &files, &rules()).unwrap();
    let [zip, crc] = &told[..] else {
        panic!("{told:?}")
    };
    assert_eq!(
        (zip.id.as_str(), zip.name.as_str()),
        ("BundledZip", "The BundledZip")
    );
    assert_eq!(zip.version.as_deref(), Some("1.2"));
    assert_eq!(zip.purl.as_deref(), Some("pkg:github/zip/zip@v1.2"));
    assert_eq!(
        zip.cpe.as_deref(),
        Some("cpe:2.3:a:zip:zip:1.2:*:*:*:*:*:*:*")
    );
    assert_eq!(
        (&crc.version, &crc.source, &crc.purl),
        (&None, &None, &None)
    );
    assert_eq!(crc.licence, "LicenseRef-Crc");
}
