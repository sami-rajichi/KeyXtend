//! The fonts and icons the tokens name exist in the repo's `assets/` folder. The app checks that named-key icons name
//! real board keys, as only it sees the board.

#![allow(
    clippy::expect_used,
    reason = "these helpers run only in tests, where a failed setup should fail the test"
)]

mod cmap;
mod fontname;
mod table;

use std::path::{Path, PathBuf};

use kx_module_api::HostOs;
use kx_theme::assets::{
    FONT_DIR, FontFiles, ICON_DIRS, ICON_EXT, ICON_PROVIDER, ICONS_AT, MARK_CIRCLE, MARKS, bundle,
    font_files, icon_file, icon_url, is_font,
};
use kx_theme::{Look, Themes};
use std::collections::BTreeSet;

/// The repo's `assets/` folder.
fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// Mark fonts that ship with Windows, so no file here can be read, and why each draws the circle and the marks.
const SYSTEM_MARK_FONTS: [(&str, &str); 1] = [(
    "Segoe UI",
    "Windows 11's Segoe UI holds U+25CC, U+064B to U+0652 and U+0670",
)];

/// The direction marks ADR-0022 weighs, LRM and RLM: a text holding one makes Qt look for a font that has it.
const DIRECTION_MARKS: [char; 2] = ['\u{200E}', '\u{200F}'];
/// Native's theme id.
const NATIVE: &str = "native";

/// Every theme's look as `host` draws it.
fn looks_on(host: HostOs) -> Vec<Look> {
    let themes = Themes::shipped().expect("tokens load").on(host).list;
    themes.into_iter().map(|t| t.look).collect()
}

/// Every theme's look on every system, as each draws it.
fn looks() -> Vec<Look> {
    HostOs::ALL.into_iter().flat_map(looks_on).collect()
}

/// The font table.
fn table() -> FontFiles {
    FontFiles::shipped().expect("the font table loads")
}

/// The bytes of every bundled font file that names itself `family`.
fn files_of(family: &str) -> Vec<Vec<u8>> {
    let files = font_files(&assets()).expect("assets/fonts reads");
    let read = files
        .iter()
        .map(|p| std::fs::read(p).expect("a font reads"));
    read.filter(|b| fontname::families(b).iter().any(|f| f == family))
        .collect()
}

/// The family names inside every font file in `assets/fonts/`, one folder per family.
fn bundled_families() -> Vec<String> {
    let files = font_files(&assets()).expect("assets/fonts reads");
    files
        .iter()
        .flat_map(|p| fontname::families(&std::fs::read(p).expect("a font reads")))
        .collect()
}

#[test]
fn the_font_list_holds_only_font_files_from_every_family() {
    let files = font_files(&assets()).expect("assets/fonts reads");
    assert!(files.iter().all(|p| is_font(p)), "{files:?}");
    let families = std::fs::read_dir(assets().join("fonts")).expect("assets/fonts reads");
    for family in families.flatten().filter(|d| d.path().is_dir()) {
        let found = files.iter().any(|f| f.starts_with(family.path()));
        assert!(found, "no font file from {}", family.path().display());
    }
    assert!(!is_font(Path::new("OFL.txt")), "licence files stay out");
}

#[test]
fn every_font_a_theme_names_on_a_system_is_bundled_or_ships_with_that_system() {
    let (bundled, table) = (bundled_families(), table());
    let mut checked = 0;
    for host in HostOs::ALL {
        for look in looks_on(host) {
            let fonts = [&look.latin_fonts, &look.arabic_fonts, &look.mark_fonts];
            for family in fonts.into_iter().flatten() {
                if table.ships(host, family) {
                    continue;
                }
                let (id, on) = (&look.id, host.name());
                assert!(
                    bundled.contains(family),
                    "{id} on {on}: no font file names itself {family}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "the check reached the bundled fonts");
}

#[test]
fn every_mark_font_a_theme_names_draws_the_dotted_circle_and_each_mark() {
    let wanted: Vec<char> = std::iter::once(MARK_CIRCLE)
        .chain(MARKS.into_iter().flatten())
        .collect();
    let mut checked = 0;
    for look in looks() {
        let id = &look.id;
        for family in &look.mark_fonts {
            if SYSTEM_MARK_FONTS.iter().any(|(f, _)| f == family) {
                continue;
            }
            let files = files_of(family);
            assert!(!files.is_empty(), "{id}: {family} is not bundled or listed");
            for (f, &c) in files
                .iter()
                .flat_map(|f| wanted.iter().map(move |c| (f, c)))
            {
                assert!(
                    cmap::maps(f, c),
                    "{id}: {family} has no U+{:04X}",
                    u32::from(c)
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 0, "the check reached the bundled fonts");
}

#[test]
fn the_mark_check_reads_real_fonts_a_latin_one_lacking_fatha() {
    let plex = files_of("IBM Plex Sans");
    assert!(!plex.is_empty(), "IBM Plex Sans is bundled");
    for f in &plex {
        assert!(!cmap::maps(f, '\u{064E}'), "a Latin font fails the check");
        assert!(cmap::maps(f, 'A'), "its letters read");
    }
}

#[test]
fn the_circle_check_reads_real_fonts_rubik_lacking_it_and_noto_holding_it() {
    let rubik = files_of("Rubik");
    assert!(!rubik.is_empty(), "Rubik is bundled");
    for f in &rubik {
        assert!(
            !cmap::maps(f, MARK_CIRCLE),
            "why Dolch's marks need their own font"
        );
        assert!(
            cmap::maps(f, 'A') && cmap::maps(f, '\u{0636}'),
            "its letters read"
        );
    }
    let noto = files_of("Noto Sans Arabic");
    assert!(!noto.is_empty() && noto.iter().all(|f| cmap::maps(f, MARK_CIRCLE)));
}

// ADR-0022 and ADR-0079: Native on Linux draws Arabic in IBM Plex Sans Arabic, which lacks LRM and RLM as ET66's does;
// Noto Sans Arabic, its next family and macOS' mark font, holds them.
#[test]
fn the_direction_mark_check_reads_real_fonts_plex_arabic_lacking_them_and_noto_holding_them() {
    let has = |f: &Vec<u8>| DIRECTION_MARKS.iter().all(|&c| cmap::maps(f, c));
    let lacks = |f: &Vec<u8>| DIRECTION_MARKS.iter().all(|&c| !cmap::maps(f, c));
    let linux = looks_on(HostOs::Linux);
    let native = linux
        .iter()
        .find(|l| l.id == NATIVE)
        .expect("Native is shipped");
    assert_eq!(
        native.arabic_fonts,
        ["IBM Plex Sans Arabic", "Noto Sans Arabic"]
    );
    let plex = files_of(&native.arabic_fonts[0]);
    assert!(
        !plex.is_empty() && plex.iter().all(lacks),
        "Plex has no LRM or RLM"
    );
    let noto = files_of(&native.arabic_fonts[1]);
    assert!(
        !noto.is_empty() && noto.iter().all(has),
        "Noto Sans Arabic has both"
    );
}

#[test]
fn the_bundle_holds_each_named_icon_once_and_every_font_under_url_safe_names() {
    let b = bundle(&assets()).expect("the bundle is found");
    let t = Themes::shipped().expect("tokens load");
    let names: BTreeSet<&str> = t.icons.names().into_iter().collect();
    let icons: Vec<String> = names
        .iter()
        .map(|n| format!("{ICONS_AT}/{n}.{ICON_EXT}"))
        .collect();
    let bundled: Vec<&str> = b.icons.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(bundled, icons, "each named icon once, flattened");
    assert!(b.icons.iter().all(|f| f.file.is_file()));
    let fonts = font_files(&assets()).expect("assets/fonts reads");
    let files: Vec<&PathBuf> = b.fonts.iter().map(|f| &f.file).collect();
    assert_eq!(files, fonts.iter().collect::<Vec<_>>(), "every font");
    let safe = |c: char| c.is_ascii_alphanumeric() || "./-_".contains(c);
    for f in &b.fonts {
        assert!(
            f.name.starts_with(FONT_DIR) && f.name.chars().all(safe),
            "{}",
            f.name
        );
    }
    let unique: BTreeSet<&str> = b.fonts.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(unique.len(), b.fonts.len(), "no two fonts share a name");
}

#[test]
fn every_icon_name_has_a_file() {
    let t = Themes::shipped().expect("tokens load");
    for name in t.icons.names() {
        assert!(
            icon_file(&assets(), name).is_some(),
            "no icon file for {name}"
        );
    }
    assert!(icon_file(&assets(), "no-such-icon").is_none());
}

/// The bundle holds one flat folder, and the first folder with a name wins, so no two folders may hold the same name.
#[test]
fn each_icon_name_sits_in_one_icon_folder() {
    let names = |dir: &str| -> Vec<String> {
        let files = std::fs::read_dir(assets().join(dir)).expect("an icon folder reads");
        let files = files.flatten().map(|f| f.path());
        let icons = files.filter(|p| p.extension().is_some_and(|e| e == ICON_EXT));
        icons
            .filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned()))
            .collect()
    };
    let mut seen = BTreeSet::new();
    for name in ICON_DIRS.into_iter().flat_map(names) {
        assert!(seen.insert(name.clone()), "{name} sits in two icon folders");
    }
    assert!(seen.contains("app") && seen.contains("settings-small"));
}

#[test]
fn qml_asks_for_icons_by_one_image_url() {
    assert_eq!(
        icon_url(),
        "image://kxicon",
        "the URL QML and the README name"
    );
    let host = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    assert!(
        ICON_PROVIDER.chars().all(host),
        "a URL host Qt matches as written"
    );
}
