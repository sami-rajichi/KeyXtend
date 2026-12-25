//! What a good site makes.

use sha2::{Digest, Sha256};

use super::super::base64::encode;
use super::super::config::tests::shipped;
use super::super::offers::Offers;
use super::super::{check, put};
use super::{Kit, LANGS, page};
use crate::dist::shipped_config;

/// The made file in the small site's table.
const OUT: &str = "out";
const FILE: &str = "index.html";

/// The text of `page` between the first `from` after its start and the next `to`.
pub(super) fn between<'a>(page: &'a str, from: &str, to: &str) -> &'a str {
    let (_, rest) = page.split_once(from).unwrap_or_else(|| panic!("no {from}"));
    rest.split_once(to).unwrap().0
}

#[test]
fn every_language_has_the_whole_page_in_its_direction() {
    let made = Kit::new().make().unwrap();
    let places: Vec<usize> = LANGS
        .iter()
        .map(|lang| {
            let dir = if *lang == "ar" { "rtl" } else { "ltr" };
            let open = format!("<article id=\"{lang}\" lang=\"{lang}\" dir=\"{dir}\">");
            assert!(made.contains(&format!("Title {lang}</h1>")), "{made}");
            made.find(&open).unwrap_or_else(|| panic!("{open}: {made}"))
        })
        .collect();
    assert!(places.is_sorted(), "{places:?}");
    assert!(
        made.starts_with("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n")
    );
    assert!(made.contains("<title>Title en</title>"));
}

#[test]
fn the_pages_rules_name_the_style_and_script_it_holds() {
    let made = Kit::new().make().unwrap();
    let rules = between(
        &made,
        "http-equiv=\"Content-Security-Policy\" content=\"",
        "\"",
    );
    for (rule, element) in [("style-src", "style"), ("script-src", "script")] {
        let body = between(&made, &format!("<{element}>"), &format!("</{element}>"));
        let want = format!("{rule} 'sha256-{}';", encode(&Sha256::digest(body)));
        assert!(
            !body.is_empty() && rules.contains(&want),
            "{want} in {rules}"
        );
    }
    assert!(rules.starts_with("default-src 'none';"), "{rules}");
    assert!(made.find("Content-Security-Policy") < made.find("<style>"));
}

#[test]
fn facts_and_settings_are_filled_in() {
    let kit = Kit::new();
    kit.text(
        "wait = { $version } waits { $set-demo-wait_ms }\n",
        "<p>{{ wait }}</p><a href=\"{{ $installer-url }}\">{{ $installer }}</a>\
         <script type=\"application/json\">{\"wait\": {{ $set-demo-wait_ms }}, \"of\": {{ $product }}}</script>",
    );
    let made = kit.make().unwrap();
    assert!(made.contains("<p>1.2.3 waits 1.5\u{a0}s</p>"), "{made}");
    assert!(made.contains("/demo/releases/download/v1.2.3/Demo-1.2.3.exe\">Demo-1.2.3.exe</a>"));
    assert!(
        made.contains("{\"wait\": 1500, \"of\": \"Demo\"}"),
        "{made}"
    );
}

#[test]
fn the_apps_own_words_are_filled_in_by_their_id() {
    let kit = Kit::new();
    kit.words("key =\n    .rclick = Hold <{ -app }>\n    .fast = v{ $version }\n-app = K\n");
    kit.text(
        "more = Turn on { $app-key-rclick }\n",
        "<div id=\"{{ $lang }}-a\"><h2>{{ more }}</h2><h3>{{ $app-key-fast }}</h3></div>",
    );
    kit.put("site/ways.toml", "key-rclick = \"a\"\nkey-fast = \"a\"\n");
    let made = kit.make().unwrap();
    assert!(made.contains("<h2>Turn on Hold &lt;K&gt;</h2>"), "{made}");
    assert!(made.contains("<h3>v1.2.3</h3>"), "{made}");
}

#[test]
fn files_join_in_the_order_of_their_names_and_line_ends_never_count() {
    let kit = Kit::new();
    kit.put("site/scripts/20-b.js", "let b = 2;\n");
    kit.put("site/pages/20-two.html", "<p>{{ title }}</p>\n");
    let made = kit.make().unwrap();
    assert!(made.contains("let a = 1;\nlet b = 2;\n"));
    assert!(made.find("<h1>Title en") < made.find("<p>Title en</p>"));
    assert_eq!(kit.make().unwrap(), made);
    kit.put("site/scripts/20-b.js", "let b = 2;\r");
    kit.put("site/pages/20-two.html", "<p>{{ title }}</p>\r\n");
    kit.put("art/dot.svg", super::SVG);
    assert_eq!(kit.make().unwrap(), made);
}

#[test]
fn a_file_that_does_not_end_its_line_never_runs_into_the_next() {
    let kit = Kit::new();
    kit.put("site/scripts/10-a.js", "let a = 1; // last note");
    kit.put("site/scripts/20-b.js", "let b = 2;");
    kit.put("site/styles/10-a.css", "p { color: red }");
    kit.put("site/styles/20-b.css", "a { color: red }");
    let made = kit.make().unwrap();
    assert!(
        made.contains("let a = 1; // last note\nlet b = 2;\n"),
        "{made}"
    );
    assert!(
        made.contains("p { color: red }\na { color: red }\n"),
        "{made}"
    );
}

#[test]
fn no_odd_line_end_is_left_for_a_browser_to_read_otherwise() {
    let kit = Kit::new();
    kit.put(
        "site/scripts/10-a.js",
        "let a = 1;\rlet b = 2;\r\r\nlet c;\n",
    );
    let made = kit.make().unwrap();
    assert!(
        made.contains("let a = 1;\nlet b = 2;\n\nlet c;\n"),
        "{made}"
    );
    assert!(!made.contains('\r'));
}

#[test]
fn a_sound_the_script_makes_may_play() {
    let made = Kit::new().make().unwrap();
    assert!(made.contains("; media-src data:; "), "{made}");
}

#[test]
fn comments_go_where_that_is_safe() {
    let kit = page("<!-- a note --><p>{{ title }}</p>");
    let style =
        "/* note */\np { color: red; /* note */ }\na/* x */.b { content: \"/* kept */\" }\n";
    kit.put("site/styles/10-a.css", style);
    let made = kit.make().unwrap();
    assert!(!made.contains("note"), "{made}");
    assert!(
        made.contains("a/**/.b { content: \"/* kept */\" }"),
        "{made}"
    );
}

#[test]
fn a_refused_build_leaves_the_last_good_page() {
    let kit = Kit::new();
    let file = kit.path(&format!("{OUT}/{FILE}"));
    let said = kit.build(check).unwrap();
    assert!(said.starts_with("in order, 2 KB of 1 MB"), "{said}");
    assert!(!file.exists(), "a check writes nothing");
    kit.build(|job| put(job, OUT, FILE)).unwrap();
    let good = std::fs::read(&file).unwrap();
    assert_eq!(good, kit.make().unwrap().into_bytes());
    kit.cut("art/dot.svg");
    let refused = kit
        .build(|job| put(job, OUT, FILE))
        .unwrap_err()
        .to_string();
    assert!(refused.ends_with("nothing written"), "{refused}");
    assert_eq!(std::fs::read(&file).unwrap(), good);
    let left = std::fs::read_dir(kit.path(OUT)).unwrap().count();
    assert_eq!(left, 1, "no half-written file stays");
}

#[test]
fn a_page_that_cannot_take_its_place_leaves_no_half_file() {
    let kit = Kit::new();
    kit.put("out/index.html/in-the-way", "x");
    let failed = kit
        .build(|job| put(job, OUT, FILE))
        .unwrap_err()
        .to_string();
    assert!(failed.contains("index.html: "), "{failed}");
    assert!(!kit.path("out/index.html.part").exists());
}

/// The page of the real sources, with each part's switch as `on`.
fn real(on: bool) -> String {
    let mut kit = Kit::new();
    kit.config = shipped();
    kit.config.parts.values_mut().for_each(|part| part.on = on);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let made = kit.build(|job| {
        let (packages, parts) = (shipped_config(), &job.config.parts);
        let offers = Offers::read(&root, &packages, parts, &job.project, "demo").unwrap();
        let root = &root;
        super::make::page(super::Job {
            root,
            offers,
            ..job
        })
    });
    made.unwrap().unwrap()
}

#[test]
fn the_real_sources_are_in_order() {
    let made = real(false);
    for lang in LANGS {
        assert!(
            made.contains(&format!("<article id=\"{lang}\" lang=\"{lang}\"")),
            "{lang}"
        );
    }
}

/// Those who listen hear more than "Copy", also at the key of a part that waits for its switch.
#[test]
fn each_copy_key_of_the_real_page_says_what_it_copies() {
    let made = real(true);
    let buttons = made.split("<button ").skip(1);
    let marks = buttons.map(|b| b.split('>').next().unwrap_or_default());
    let keys: Vec<_> = marks.filter(|b| b.contains("data-do=\"copy\"")).collect();
    assert_eq!(keys.len(), 2 * LANGS.len(), "{keys:?}");
    for key in keys {
        assert!(key.contains(" aria-"), "a key only says Copy: {key}");
    }
}
