//! Tests of the parts list over made-up parts and the real tables.

use std::path::Path;

use super::*;
use crate::dist::config::tests::shipped;
use crate::dist::facts::tests::sample;
use crate::licences::Inside;

/// Where the made-up crates lie on a made-up PC, which no list may tell.
const HOME: &str = "/home/someone";

/// The crate `name`, offered under `licence`.
fn made(name: &str, version: &str, licence: &str) -> Crate {
    Crate {
        name: name.into(),
        version: version.into(),
        licence: licence.into(),
        dir: Path::new(HOME).join(name),
    }
}

/// A part without a version.
fn part(name: &str, licence: &str, source: &str, inside: Vec<Inside>) -> Shipped {
    Shipped {
        name: name.into(),
        version: None,
        licence: licence.into(),
        source: source.into(),
        data: name == "Letters",
        inside,
    }
}

/// Two programs that share a crate, and three other parts.
fn sample_held() -> Held {
    let (a, b) = (
        made("a", "1.0.0", "MIT/Apache-2.0"),
        made("b", "2.0.0+x", "MIT"),
    );
    let zip = Inside {
        id: "BundledZip".into(),
        name: "Zip".into(),
        version: Some("1.2".into()),
        licence: "Zlib".into(),
        source: Some("https://zip.example".into()),
        copyright: None,
        purl: Some("pkg:github/zip/zip@v1.2".into()),
        cpe: None,
    };
    Held {
        programs: vec![
            ("keyxtend".into(), vec![a.clone(), b]),
            ("keyxtend-worker".into(), vec![a]),
        ],
        parts: vec![
            part("Qt", "LGPL-3.0-only; more", "https://qt.example", vec![zip]),
            part("Letters", "OFL-1.1", "named in CREDITS.txt", Vec::new()),
            part(
                "Two",
                "MIT",
                "https://a.example and https://b.example",
                Vec::new(),
            ),
        ],
    }
}

const LOCK_TEXT: &str = r#"
version = 4
[[package]]
name = "keyxtend"
version = "1.0.0"
[[package]]
name = "a"
version = "1.0.0"
checksum = "aa11"
[[package]]
name = "b"
version = "2.0.0+x"
checksum = "bb22"
"#;

/// The list of `held` on `host` at the commit `hash`.
fn made_list(held: &Held, host: Host, hash: &str) -> Result<String, String> {
    let commit = Commit {
        time: 1_798_000_000,
        date: "2026-12-22".into(),
        hash: hash.into(),
    };
    let about = About {
        facts: &sample(),
        commit: &commit,
        target: &format!("x86_64-{}", host.name()),
    };
    list(&about, held, &sums(LOCK_TEXT)?)
}

/// The sample's list, read back.
fn read() -> Value {
    serde_json::from_str(&made_list(&sample_held(), Host::Linux, "07d5").unwrap()).unwrap()
}

/// The component named `reference`.
fn find(list: &Value, reference: &str) -> Value {
    let all = list["components"].as_array().unwrap();
    let found = all.iter().find(|c| c["bom-ref"] == reference);
    found.unwrap_or_else(|| panic!("no {reference}")).clone()
}

#[test]
fn the_list_says_what_it_is_of() {
    let list = read();
    assert_eq!(list["bomFormat"], "CycloneDX");
    assert_eq!(list["specVersion"], "1.6");
    assert_eq!(list["version"], 1);
    let of = &list["metadata"]["component"];
    assert_eq!(
        (&of["name"], &of["version"]),
        (&json!("KeyXtend"), &json!("0.9.11-test"))
    );
    assert_eq!(list["metadata"]["supplier"]["name"], "Sami Rajichi");
    let own = &list["metadata"]["properties"];
    assert_eq!(
        own[0],
        json!({ "name": "keyxtend:commit", "value": "07d5" })
    );
    assert_eq!(
        own[1],
        json!({ "name": "keyxtend:target", "value": "x86_64-linux" })
    );
}

#[test]
fn each_part_is_told_as_the_format_asks() {
    let list = read();
    let b = "pkg:cargo/b@2.0.0%2Bx";
    let want = json!({
        "type": "library", "bom-ref": b, "purl": b, "name": "b", "version": "2.0.0+x",
        "licenses": [{ "expression": "MIT" }], "hashes": [{ "alg": "SHA-256", "content": "bb22" }],
    });
    assert_eq!(find(&list, b), want);
    let a = find(&list, "pkg:cargo/a@1.0.0");
    assert_eq!(
        a["licenses"],
        json!([{ "expression": "MIT OR Apache-2.0" }])
    );
    let zip = json!({
        "type": "library", "bom-ref": "BundledZip", "name": "Zip", "version": "1.2", "purl": "pkg:github/zip/zip@v1.2",
        "licenses": [{ "expression": "Zlib" }],
        "externalReferences": [{ "type": "distribution", "url": "https://zip.example" }],
    });
    assert_eq!(find(&list, "BundledZip"), zip);
    let letters = json!({
        "type": "data", "bom-ref": "Letters", "name": "Letters", "licenses": [{ "license": { "id": "OFL-1.1" } }],
    });
    assert_eq!(find(&list, "Letters"), letters);
    let qt = find(&list, "Qt");
    assert_eq!(
        qt["licenses"],
        json!([{ "license": { "name": "LGPL-3.0-only; more" } }])
    );
    assert_eq!(
        find(&list, "Two")["externalReferences"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(find(&list, "keyxtend")["type"], "application");
}

#[test]
fn each_part_belongs_to_what_holds_it() {
    let list = read();
    let on = |of: &str| {
        let all = list["dependencies"].as_array().unwrap();
        let found = all.iter().find(|d| d["ref"] == of);
        found.unwrap_or_else(|| panic!("no {of}"))["dependsOn"].clone()
    };
    let whole = ["keyxtend", "keyxtend-worker", "Qt", "Letters", "Two"];
    assert_eq!(on("KeyXtend@0.9.11-test"), json!(whole));
    let (a, b) = ("pkg:cargo/a@1.0.0", "pkg:cargo/b@2.0.0%2Bx");
    assert_eq!(on("keyxtend"), json!([a, b]));
    assert_eq!(on("keyxtend-worker"), json!([a]));
    assert_eq!(on("Qt"), json!(["BundledZip"]));
    // Every name used is a component's, and each component stands once.
    assert_eq!(list["components"].as_array().unwrap().len(), 8);
}

#[test]
fn the_same_commit_gives_the_same_list_and_another_one_another_number() {
    let make = |host, hash| made_list(&sample_held(), host, hash).unwrap();
    assert_eq!(make(Host::Linux, "07d5"), make(Host::Linux, "07d5"));
    let number = |text: String| {
        let list: Value = serde_json::from_str(&text).unwrap();
        list["serialNumber"].as_str().unwrap().to_owned()
    };
    let one = number(make(Host::Linux, "07d5"));
    assert_ne!(one, number(make(Host::Linux, "07d6")));
    assert_ne!(one, number(make(Host::Windows, "07d5")));
    // The same commit made with another version of a tool's part is another list.
    let mut held = sample_held();
    held.parts[1].version = Some("2".into());
    let newer = made_list(&held, Host::Linux, "07d5").unwrap();
    assert_ne!(one, number(newer));
    // CycloneDX's own pattern of a serial number.
    let groups: Vec<&str> = one.strip_prefix("urn:uuid:").unwrap().split('-').collect();
    let lengths: Vec<usize> = groups.iter().map(|g| g.len()).collect();
    assert_eq!(lengths, [8, 4, 4, 4, 12]);
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    assert!(groups.iter().all(|g| g.chars().all(hex)), "{one}");
    assert!(
        groups[2].starts_with('8') && groups[3].starts_with('8'),
        "{one}"
    );
}

#[test]
fn no_folder_of_the_machine_is_in_the_list() {
    let text = made_list(&sample_held(), Host::Linux, "07d5").unwrap();
    assert!(!text.contains(HOME) && !text.contains(env!("CARGO_MANIFEST_DIR")));
}

#[test]
fn a_crate_without_a_fingerprint_and_two_parts_of_one_name_are_refused() {
    let mut held = sample_held();
    held.programs[1].1.push(made("c", "1.0.0", "MIT"));
    let refused = made_list(&held, Host::Linux, "07d5").unwrap_err();
    assert!(refused.contains("c 1.0.0"), "{refused}");
    let mut held = sample_held();
    held.parts.push(part("Qt", "MIT", "", Vec::new()));
    let refused = made_list(&held, Host::Linux, "07d5").unwrap_err();
    assert!(refused.contains("two parts are named Qt"), "{refused}");
}

#[test]
fn windows_packages_hold_the_uninstaller_too() {
    let inno = added(&shipped(), Host::Windows).unwrap();
    assert_eq!(inno.version, Some(shipped().windows.inno.version));
    assert!(inno.name.starts_with("Inno Setup"));
    assert_eq!(added(&shipped(), Host::Linux), None);
}

/// A one-word licence is told as an SPDX id, so each such word in the table must be one.
#[test]
fn every_one_word_licence_of_the_table_is_spdxs_own() {
    let table = crate::licences::Table::load().unwrap();
    let words = table.parts.iter().map(|p| p.licence.as_str());
    let words: BTreeSet<&str> = words.filter(|l| !l.contains(' ')).collect();
    let known = ["CC0-1.0", "HPND-sell-variant", "MIT", "OFL-1.1"];
    assert_eq!(words.into_iter().collect::<Vec<_>>(), known);
}
