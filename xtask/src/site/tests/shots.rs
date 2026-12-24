//! The pictures of the app: each stands once per language, or once for all, and per lamp, with the places the page's
//! numbers point at.

use kx_theme::Rgba;

use super::super::{base64, paper};
use super::{Kit, Need};

const AT: &str = "pages/10-one.html, line 5";
const LOOKS: [&str; 2] = ["day", "evening"];
/// The language of a picture without words.
const ALL: &str = "all";
/// A page that shows a picture with one of its marks.
const PAGE: &str = "<figure>{{ @shot key dot }}<b data-at=\"{{ @mark key spot }}\"></b></figure>";

/// A PNG that says it is `wide`×`high`.
fn png(wide: u32, high: u32) -> Vec<u8> {
    let head = [wide.to_be_bytes(), high.to_be_bytes()].concat();
    let mut made = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, body) in [
        (b"IHDR", [&head[..], &[8, 2, 0, 0, 0]].concat()),
        (b"IEND", Vec::new()),
    ] {
        made.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
        made.extend([name, &body[..], b"CCCC"].concat());
    }
    made
}

/// A PNG of 200×100 points that all have the only `colour` of its list.
fn one_colour(colour: Rgba) -> Vec<u8> {
    let mut made = Vec::new();
    let mut coder = ::png::Encoder::new(&mut made, 200, 100);
    coder.set_color(::png::ColorType::Indexed);
    coder.set_palette(vec![colour.r, colour.g, colour.b]);
    let mut writer = coder.write_header().unwrap();
    writer.write_image_data(&vec![0; 200 * 100]).unwrap();
    writer.finish().unwrap();
    made
}

/// One entry of the table.
fn entry(lang: &str, look: &str) -> String {
    format!(
        "[[shot]]\nname = \"key\"\nlang = \"{lang}\"\nlook = \"{look}\"\nsize = [200, 100]\nscale = 2\nreal = true\n\
         [shot.marks]\nspot = [20, 10, 40, 30]\n"
    )
}

/// A site with every picture of `key`, whose table is changed by `change`.
fn site(change: impl Fn(String) -> String) -> Kit {
    site_in(&super::LANGS, change)
}

/// The same with its pictures in `langs`.
fn site_in(langs: &[&str], change: impl Fn(String) -> String) -> Kit {
    let kit = Kit::new();
    kit.text("", PAGE);
    let mut table = String::new();
    for lang in langs {
        for look in LOOKS {
            table += &entry(lang, look);
            kit.put(
                &format!("site/pictures/shots/key-{lang}-{look}.png"),
                png(200, 100),
            );
        }
    }
    kit.put("site/shots.toml", change(table));
    kit
}

/// The site as it is right.
fn whole() -> Kit {
    site(|table| table)
}

/// How often `made` holds `what`.
fn count(made: &str, what: &str) -> usize {
    made.matches(what).count()
}

#[test]
fn a_shot_stands_for_the_day_and_the_evening_at_its_size_on_the_page() {
    let made = whole().make().unwrap();
    let day = "<svg class=\"day\" width=\"100\" height=\"50\" viewBox=\"0 0 100 50\" role=\"img\" \
               aria-label=\"A dot\"><use href=\"#shot-key-en-day\"/></svg>";
    assert_eq!(count(&made, day), 1, "{made}");
    assert_eq!(count(&made, "<svg class=\"evening\" width=\"100\""), 3);
    assert!(made.contains("<b data-at=\"10 10 20 30\"></b>"), "{made}");
}

#[test]
fn every_picture_is_written_once_after_the_pages() {
    let made = whole().make().unwrap();
    let data =
        "<image id=\"shot-key-en-day\" width=\"100\" height=\"50\" href=\"data:image/png;base64,";
    assert_eq!(count(&made, data), 1, "{made}");
    assert_eq!(count(&made, "<image "), 6);
    assert!(made.find(data) > made.rfind("<use "), "{made}");
}

#[test]
fn where_scripts_run_each_picture_is_a_text_until_a_page_needs_it() {
    let made = whole().make().unwrap();
    let kept = "<noscript id=\"kept-shot-key-en-day\" data-size=\"200 100\"><svg><image \
                id=\"shot-key-en-day\" ";
    assert_eq!(count(&made, kept), 1, "{made}");
    assert_eq!(count(&made, "/></svg></noscript>"), 6, "{made}");
    assert_eq!(count(&made, "<noscript "), 6, "{made}");
}

#[test]
fn the_ground_a_picture_was_taken_on_lets_the_pages_paper_through() {
    let kit = whole();
    let [day, evening] = kit.config.paper.values().collect::<Vec<_>>()[..] else {
        panic!("one ground per lamp");
    };
    for (look, ground, other) in [("day", day, evening), ("evening", evening, day)] {
        let flat = one_colour(*ground);
        kit.put(&format!("site/pictures/shots/key-en-{look}.png"), &flat);
        let made = kit.make().unwrap();
        let [clear, wrong] = [ground, other].map(|g| base64::encode(&paper::through(&flat, *g)));
        assert!(
            made.contains(&clear) && clear != base64::encode(&flat),
            "{look}"
        );
        assert!(!made.contains(&wrong), "{look}");
    }
}

#[test]
fn a_picture_without_words_stands_once_for_all_languages() {
    let made = site_in(&[ALL], |t| t).make().unwrap();
    assert_eq!(count(&made, "<image "), 2, "{made}");
    assert_eq!(count(&made, "<use href=\"#shot-key-all-day\"/>"), 3);
    assert_eq!(count(&made, "<b data-at=\"10 10 20 30\"></b>"), 3);
}

#[test]
fn a_picture_for_all_languages_and_for_one_is_refused() {
    let both = site_in(&[ALL, "fr"], |t| t);
    both.refused("shots.toml", "key is there for all languages and for fr");
    let half = site_in(&[ALL], |t| t.replace(&entry(ALL, "day"), ""));
    half.tells("shots.toml", "key lacks its picture for all by day");
    let none = site_in(&[ALL, "xx"], |t| t);
    none.tells("shots.toml", "key is there for xx, which is no language");
}

#[test]
fn a_page_without_shots_has_no_place_for_them() {
    assert!(!Kit::new().make().unwrap().contains("id=\"shots\""));
}

#[test]
fn a_scale_may_be_a_fraction() {
    let made = site(|t| t.replace("scale = 2\n", "scale = 2.5\n")).make();
    assert!(made.unwrap().contains("width=\"80\" height=\"40\""));
}

#[test]
fn a_mark_that_lies_elsewhere_in_the_evening_has_both_places() {
    let evening = |t: String| {
        let parts: Vec<_> = t.split("[[shot]]").collect();
        let moved = parts.iter().map(|p| {
            let x = if p.contains("evening") { 50 } else { 20 };
            p.replace("[20, 10, 40, 30]", &format!("[{x}, 10, 40, 30]"))
        });
        moved.collect::<Vec<_>>().join("[[shot]]")
    };
    let made = site(evening).make().unwrap();
    assert!(
        made.contains("data-at=\"10 10 20 30 25 10 20 30\""),
        "{made}"
    );
}

#[test]
fn a_shot_or_a_mark_that_is_not_there_is_refused() {
    let shows = |body: &str, why: &str| {
        let kit = whole();
        kit.text("", &format!("{PAGE}{body}"));
        kit.tells(AT, why);
    };
    shows("{{ @shot none dot }}", "no shot is named none");
    shows(
        "<b data-at=\"{{ @mark key hole }}\"></b>",
        "the shot key has no mark hole in en",
    );
    shows(
        "<p title=\"{{ @shot key dot }}\">{{ dot }}</p>",
        "stands between two tags",
    );
    shows(
        "<p>{{ @mark key spot }}</p>",
        "stands in an attribute for the script",
    );
}

#[test]
fn a_table_that_does_not_fit_its_pictures_is_refused() {
    let cases: [(&dyn Fn(String) -> String, &str); 6] = [
        (
            &|t| t.replacen("[20, 10, 40, 30]", "[180, 10, 40, 30]", 1),
            "spot lies outside",
        ),
        (
            &|t| t.replacen("size = [200, 100]", "size = [100, 100]", 1),
            "is 200×100 and not 100×100",
        ),
        (
            &|t| t.replacen("scale = 2", "scale = 1", 1),
            "has another size on the page",
        ),
        (&|t| t.replacen("scale = 2", "scale = 0", 1), "has no scale"),
        (
            &|t| t.replacen(&entry("fr", "day"), "", 1),
            "key lacks its picture for fr by day",
        ),
        (&|t| t + &entry("en", "day"), "is there twice"),
    ];
    for (change, why) in cases {
        site(change).tells("shots.toml", why);
    }
    site(|_| "name = 1\n".into()).tells("shots.toml", "did not read");
}

#[test]
fn a_picture_without_its_entry_and_an_entry_without_its_picture_are_refused() {
    let kit = whole();
    kit.put("site/pictures/shots/old-en-day.png", png(1, 1));
    kit.refused("pictures/shots/old-en-day.png", "is used nowhere");
    let kit = whole();
    kit.cut("site/pictures/shots/key-en-day.png");
    kit.tells("shots.toml", "shots/key-en-day.png is missing");
}

#[test]
fn a_stand_in_stays_out_of_the_page_to_be_published() {
    let mut kit = site(|t| t.replace("real = true", "real = false"));
    assert!(kit.make().is_ok(), "{:?}", kit.make());
    kit.shots = Need::Real;
    kit.refused("shots.toml", "key is a stand-in");
    let mut kit = whole();
    kit.shots = Need::Real;
    assert!(kit.make().is_ok(), "{:?}", kit.make());
}

#[test]
fn the_page_that_draws_stand_ins_leaves_the_pictures_there_are_alone() {
    let mut kit = whole();
    kit.shots = Need::None;
    assert!(kit.make().is_ok(), "{:?}", kit.make());
}

#[test]
fn the_page_that_draws_stand_ins_needs_no_picture_yet() {
    let mut kit = Kit::new();
    kit.text("", PAGE);
    kit.shots = Need::None;
    let made = kit.make().unwrap();
    assert!(
        made.contains("<figure><b data-at=\"\"></b></figure>"),
        "{made}"
    );
}
