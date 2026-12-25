//! The whole folder, over this workspace's own assets and texts and a made-up Qt.

use std::path::Path;

use super::super::gather::{Source, gather};
use super::super::table::Table;
use crate::test_support::TempDir;

/// This workspace.
pub(super) fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// A folder with Rust's notice and a Qt whose one list names one library.
pub(super) fn tools(label: &str) -> TempDir {
    let dir = TempDir::new(label);
    let write = |rel: &str, text: &str| {
        let path = crate::devtools::paths::join_rel(dir.path().to_path_buf(), rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "rust/share/doc/rust/COPYRIGHT-library.html",
        "<html>std</html>",
    );
    let list = r#"{"packages": [{"SPDXID": "Core", "name": "Core"}],
        "files": [{"SPDXID": "f", "fileName": "./bin/Qt6Core.dll"}],
        "relationships": [{"spdxElementId": "Core", "relationshipType": "CONTAINS", "relatedSpdxElement": "f"}]}"#;
    write("qt/sbom/qtbase.spdx.json", list);
    dir
}

/// What the folder holds on `system`.
fn made(system: &str, root: &Path) -> Result<Vec<(String, String)>, String> {
    let dir = tools("gather");
    let qt = dir.path().join("qt");
    let source = Source {
        system,
        root,
        rust: dir.path().join("rust"),
        qt: (&qt, "9.8.7"),
        qt_files: vec!["bin/Qt6Core.dll".to_string()],
        metadata: r#"{"packages": []}"#,
        trees: Vec::new(),
    };
    let table = Table::load().unwrap();
    let files = gather(&table, &source).map_err(|e| e.to_string())?;
    let names: Vec<String> = files.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(
        names,
        table.planned(system),
        "the plan and the folder agree"
    );
    Ok(files)
}

#[test]
fn the_folder_holds_every_planned_notice_and_none_is_empty() {
    for system in ["windows", "linux"] {
        let files = made(system, root()).unwrap();
        for (name, text) in &files {
            assert!(!text.trim().is_empty() && !text.contains('\r'), "{name}");
            assert!(!text.contains("{qt}"), "{name}");
        }
    }
}

#[test]
fn the_list_names_each_part_its_licence_its_source_and_its_files() {
    let files = made("windows", root()).unwrap();
    let (_, list) = files.iter().find(|(name, _)| name == "README.txt").unwrap();
    for said in [
        "Qt 9.8.7\n",
        "Copyright (C) The Qt Company Ltd. and other contributors",
        "https://download.qt.io/archive/qt/9.8/9.8.7/single/qt-everywhere-src-9.8.7.tar.xz",
        "LGPL-3.0.txt",
        "replace them with your own",
        "The FreeType Project (www.freetype.org)",
        "Imlib2",
        "https://publicsuffix.org/list/public_suffix_list.dat",
        "Microsoft Visual C++ runtime",
        "  Licence: OFL-1.1\n",
        "  Text: rubik.txt\n",
        "  Source: https://lucide.dev\n",
    ] {
        assert!(list.contains(said), "{said} in {list}");
    }
    assert!(!list.contains("ICU"), "another system's part");
}

#[test]
fn a_compiled_in_font_without_a_notice_is_refused_by_its_folder() {
    let dir = TempDir::new("gather-font");
    let font = dir.path().join("assets").join("fonts").join("newfont");
    std::fs::create_dir_all(font).unwrap();
    let refused = made("windows", dir.path()).unwrap_err();
    assert!(refused.contains("assets/fonts/newfont"), "{refused}");
}

/// True if a text of the folder on `system` holds `said`.
fn holds(system: &str, said: &str) -> bool {
    let files = made(system, root()).unwrap();
    files.iter().any(|(_, text)| text.contains(said))
}

#[test]
fn the_engine_carries_every_notice_its_own_source_files_hold() {
    for system in ["windows", "linux"] {
        for said in [
            "Copyright 2024 Mozilla Foundation",
            "Copyright (c) 2023 Jeffrey Quesnelle and Bowen Peng",
            "Sleef is Copyright Naoki Shibata and contributors",
            "Boost Software License - Version 1.0",
        ] {
            assert!(holds(system, said), "{said} on {system}");
        }
    }
}

#[test]
fn linux_carries_the_notice_of_waylands_core_protocol() {
    let said = "Copyright © 2008-2011 Kristian Høgsberg";
    assert!(holds("linux", said));
    assert!(!holds("windows", said), "another system's part");
}

/// The refusal of a workspace whose asset folders are empty but for `entry`, a folder if it has no dot.
fn refused_with(label: &str, entry: &str) -> String {
    let dir = TempDir::new(label);
    for folder in ["fonts", "icons", "sounds"] {
        std::fs::create_dir_all(dir.path().join("assets").join(folder)).unwrap();
    }
    let at = crate::devtools::paths::join_rel(dir.path().to_path_buf(), entry);
    if entry.contains('.') {
        std::fs::write(at, b"x").unwrap();
    } else {
        std::fs::create_dir_all(at).unwrap();
    }
    made("windows", dir.path()).unwrap_err()
}

#[test]
fn a_new_icon_set_or_sound_without_a_notice_is_refused_as_a_font_is() {
    for entry in [
        "assets/icons/newset",
        "assets/icons/new.svg",
        "assets/sounds/new.wav",
    ] {
        let refused = refused_with("gather-asset", entry);
        assert!(refused.contains(entry), "{refused}");
    }
}

#[test]
fn our_own_assets_and_those_a_part_names_pass() {
    for entry in [
        "assets/icons/app",
        "assets/sounds/cherry-key-1.wav",
        "assets/sounds/CC0-1.0.txt",
    ] {
        let refused = refused_with("gather-own", entry);
        assert!(
            !refused.contains("no part in the table"),
            "{entry}: {refused}"
        );
    }
}

#[test]
fn a_notice_that_is_gone_is_named() {
    let dir = TempDir::new("gather-gone");
    for folder in ["fonts", "icons", "sounds"] {
        std::fs::create_dir_all(dir.path().join("assets").join(folder)).unwrap();
    }
    let refused = made("windows", dir.path()).unwrap_err();
    assert!(
        refused.contains("licenses/standard/Apache-2.0.txt"),
        "{refused}"
    );
}
