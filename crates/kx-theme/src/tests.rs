//! The joined token files: each parses alone and holds its own sections, so a section sits in one file only.

use std::collections::BTreeMap;

/// Each top-level section of `files` with the file that holds it, or the first section two files hold, with both.
fn owners<'a>(files: &[(&'a str, &str)]) -> Result<BTreeMap<String, &'a str>, String> {
    let mut found = BTreeMap::new();
    for &(file, text) in files {
        let table: toml::Table = text.parse().map_err(|e| format!("{file}: {e}"))?;
        for section in table.keys() {
            if let Some(first) = found.insert(section.clone(), file) {
                return Err(format!("[{section}] sits in {first} and {file}"));
            }
        }
    }
    Ok(found)
}

#[test]
fn each_section_of_the_sizes_and_icons_sits_in_one_file_only() {
    let shape = owners(crate::SHAPE_FILES).expect("the sizes' files");
    let icons = owners(crate::ICONS_FILES).expect("the icons' files");
    for keyboard in [
        "bar", "legend", "dpad", "chips", "tray", "ring", "badge", "extra",
    ] {
        assert_eq!(shape[keyboard], "shape.toml", "[{keyboard}]");
    }
    let panels = [
        "caption", "panel", "notice", "menu", "list", "clip", "fill", "voice",
    ];
    for panel in panels {
        assert_eq!(shape[panel], "panels.toml", "[{panel}]");
    }
    for keyboard in [
        "keys",
        "system_key",
        "bar",
        "dpad",
        "tray",
        "chips",
        "words",
    ] {
        assert_eq!(icons[keyboard], "icons.toml", "[{keyboard}]");
    }
    for panel in ["clip", "fill", "voice"] {
        assert_eq!(icons[panel], "panels_icons.toml", "[{panel}]");
    }
    let names = |files: &[(&str, &str)]| files.iter().map(|f| f.0).collect::<Vec<_>>().join(", ");
    assert_eq!(
        crate::SHAPE_FILE,
        names(crate::SHAPE_FILES),
        "errors name every file"
    );
    assert_eq!(crate::ICONS_FILE, names(crate::ICONS_FILES));
}

#[test]
fn a_section_written_in_two_files_is_named_and_the_loader_refuses_it() {
    let twice = [
        ("a.toml", "[bar]\ngap_px = 4.0\n"),
        ("b.toml", "[bar]\ngap_px = 5.0\n"),
    ];
    let e = owners(&twice).expect_err("two [bar]");
    assert_eq!(e, "[bar] sits in a.toml and b.toml");
    let again = format!("{}\n[caption]\npad_px = 3.0\n", crate::SHAPE);
    assert!(
        crate::shape::parse(&again).is_err(),
        "the joined text refuses it too"
    );
    let again = format!("{}\n[voice]\ncancel = \"x\"\n", crate::ICONS);
    assert!(crate::icons::parse(&again).is_err());
}

#[test]
fn the_loader_reads_the_files_these_checks_read_in_order() {
    let joined = |files: &[(&str, &str)]| files.iter().map(|f| f.1).collect::<String>();
    assert_eq!(joined(crate::SHAPE_FILES), crate::SHAPE);
    assert_eq!(joined(crate::ICONS_FILES), crate::ICONS);
}
