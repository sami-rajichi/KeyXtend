//! What the package says of itself: its control fields, its licence note, and the software centres' file.

use super::*;

/// The English summary, which the control file and the software centres' file both take.
const SUMMARY: &str = "Keyboard and mouse in one, on your screen, all with one click";

/// The control field `name`, on one line.
fn field<'a>(package: &'a Package, name: &str) -> &'a str {
    let lines = control(package, "control").lines();
    let mut values = lines.filter_map(|l| l.strip_prefix(name)?.strip_prefix(": "));
    values.next().unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn the_fields_name_the_package_its_version_and_its_maker() {
    let p = made();
    for (name, want) in [
        ("Package", "keyxtend"),
        ("Version", "0.9.11~test"),
        ("Architecture", "amd64"),
        (
            "Maintainer",
            "Sami Rajichi <59516997+sami-rajichi@users.noreply.github.com>",
        ),
        ("Homepage", "https://sami-rajichi.github.io/KeyXtend/"),
        ("Description", SUMMARY),
    ] {
        assert_eq!(field(&p, name), want);
    }
}

#[test]
fn it_needs_each_package_of_the_stages_table_once() {
    let p = made();
    let needs: Vec<&str> = field(&p, "Depends").split(", ").collect();
    assert!(needs.contains(&"libc6 (>= 2.35)"), "{needs:?}");
    assert!(needs.contains(&"libglib2.0-0t64 | libglib2.0-0"));
    assert!(needs.contains(&"libasound2t64 | libasound2"));
    let stage = stage_config();
    let names: std::collections::BTreeSet<_> = stage.linux.system.values().collect();
    assert_eq!(needs.len(), names.len());
    assert!(needs.is_sorted(), "{needs:?}");
}

/// Debian counts each file in KiB, rounded up, and one for each folder and link.
#[test]
fn the_installed_size_counts_every_item() {
    let p = made();
    let size: u64 = field(&p, "Installed-Size").parse().unwrap();
    let kib = |i: &Item| match &i.what {
        What::File { .. } => 2,
        What::Text(text) | What::Script(text) => (text.len() as u64).div_ceil(1024),
        What::Link(_) => 1,
    };
    let folders = tree::folders(p.items.iter());
    assert!(folders.contains("opt/keyxtend/bin") && folders.contains("usr"));
    let want = p.items.iter().map(kib).sum::<u64>() + folders.len() as u64;
    assert_eq!(size, want);
}

#[test]
fn the_long_description_keeps_debians_form() {
    let p = made();
    let text = control(&p, "control");
    let (_, long) = text.split_once("\nDescription: ").unwrap();
    let lines: Vec<&str> = long.lines().skip(1).collect();
    assert!(lines.len() > 5 && text.ends_with('\n'));
    for line in &lines {
        assert!(line.starts_with(' ') && line.len() <= 80, "{line:?}");
    }
    assert_eq!(lines.iter().filter(|l| **l == " .").count(), 1);
    let summary = field(&p, "Description");
    assert!(summary.len() < 80 && !summary.ends_with('.'));
}

#[test]
fn the_licence_note_holds_the_licence_and_says_where_the_rest_lies() {
    let p = made();
    let note = text(&p, "usr/share/doc/keyxtend/copyright");
    let licence = std::fs::read_to_string(root().join("LICENSE")).unwrap();
    assert!(note.contains(&licence.replace("\r\n", "\n")));
    assert!(note.contains("/opt/keyxtend/bin/licenses"), "{note}");
    assert!(note.contains("https://github.com/sami-rajichi/KeyXtend"));
}

#[test]
fn software_centres_read_every_language() {
    let p = made();
    let xml = text(
        &p,
        "usr/share/metainfo/io.github.sami_rajichi.KeyXtend.metainfo.xml",
    );
    for part in [
        "<id>io.github.sami_rajichi.KeyXtend</id>",
        "<name>KeyXtend</name>",
        "<name>Sami Rajichi</name>",
        &format!("<summary>{SUMMARY}</summary>"),
        "<summary xml:lang=\"fr\">Clavier et souris",
        "<summary xml:lang=\"ar\">لوحة مفاتيح وماوس",
        "<p>KeyXtend is",
        "<p xml:lang=\"fr\">KeyXtend est",
        "<p xml:lang=\"ar\">يجمع KeyXtend",
        "LicenseRef-proprietary=https://github.com/sami-rajichi/KeyXtend/blob/v0.9.11-test/packaging/agreement/en.md<",
        "<launchable type=\"desktop-id\">keyxtend.desktop</launchable>",
        "<release version=\"0.9.11-test\" date=\"2026-12-22\"/>",
        "/KeyXtend/tickets</url>",
    ] {
        assert!(xml.contains(part), "{part} in {xml}");
    }
    assert!(!xml.contains('@'), "{xml}");
}

/// Linux has no video recording and no full powers, so its texts promise neither, and name no other system. They tell
/// where Snip takes no pictures, as that is Ubuntu's usual desktop.
#[test]
fn the_texts_promise_only_what_linux_has() {
    let body = include_str!("../../../../../packaging/linux/texts.toml");
    let texts: Texts = toml::from_str(body).unwrap();
    for (lang, text) in &texts {
        let all = format!("{} {}", text.summary, text.description.join(" "));
        for word in ["Windows", "winget", "recording", "enregistrements", "يسجّل"] {
            assert!(!all.contains(word), "{lang}: {word}");
        }
        assert!(all.contains("GNOME") && all.contains("Wayland"), "{lang}");
    }
}

#[test]
fn a_text_with_marks_is_written_as_text() {
    assert_eq!(
        metainfo::escaped("a<b & \"c\">"),
        "a&lt;b &amp; &quot;c&quot;&gt;"
    );
}
