//! Pictures that stop a build: missing, unused, without their description, twice, or with hidden notes.

use super::super::base64::encode;
use super::{Kit, SVG, page};

const AT: &str = "pages/10-one.html, line 5";

#[test]
fn a_missing_picture_is_refused() {
    page("<img src=\"{{ @picture none.svg }}\" alt=\"{{ dot }}\">")
        .refused(AT, "none.svg is missing");
    let kit = Kit::new();
    kit.cut("site/pictures/fr/shot.svg");
    kit.refused("pages/10-one.html, line 3", "fr/shot.svg is missing");
}

#[test]
fn a_picture_used_nowhere_is_refused() {
    let kit = Kit::new();
    kit.put("site/pictures/old.svg", SVG);
    kit.refused("pictures/old.svg", "is used nowhere");
    let mut kit = Kit::new();
    kit.put("art/old.svg", SVG);
    let old = ("old.svg".to_owned(), "art/old.svg".to_owned());
    kit.config.pictures.extend([old]);
    assert_eq!(kit.make().unwrap_err(), ["art/old.svg: is used nowhere"]);
}

#[test]
fn a_name_for_two_pictures_is_refused() {
    let kit = Kit::new();
    kit.put("site/pictures/dot.svg", SVG);
    let want = "art/dot.svg: has the name of another picture, dot.svg";
    assert_eq!(kit.make().unwrap_err(), [want]);
}

#[test]
fn a_picture_without_its_description_is_refused() {
    let bad = [
        "<img src=\"{{ @picture dot.svg }}\">",
        "<img src=\"{{ @picture dot.svg }}\" alt>",
        "<img src=\"{{ @picture dot.svg }}\" alt=\"\">",
        "<img src=\"{{ @picture dot.svg }}\" alt=\" \">",
    ];
    for body in bad {
        page(body).refused(AT, "needs its description");
    }
    page("<img alt=\"{{ dot }}\">").refused(AT, "needs a picture");
}

#[test]
fn a_picture_both_for_all_languages_and_for_each_is_refused() {
    let kit = Kit::new();
    kit.put("site/pictures/shot.svg", SVG);
    let faults = kit.make().unwrap_err();
    assert!(
        faults[0].contains("shot.svg is there for one language and for all"),
        "{faults:?}"
    );
}

#[test]
fn a_picture_of_an_unknown_kind_is_refused() {
    let kit = page("<img src=\"{{ @picture a.bmp }}\" alt=\"{{ dot }}\">");
    kit.put("site/pictures/a.bmp", "x");
    let faults = kit.make().unwrap_err();
    assert!(
        faults[0].contains("a.bmp is of no kind the page takes"),
        "{faults:?}"
    );
}

#[test]
fn a_style_takes_its_pictures_as_data_and_nothing_else() {
    let kit = Kit::new();
    kit.put("site/pictures/bg.svg", SVG);
    kit.put(
        "site/styles/10-a.css",
        "p { background: url(\"bg.svg\") }\n",
    );
    let made = kit.make().unwrap();
    assert!(
        made.contains("background: url(\"data:image/svg+xml;base64,"),
        "{made}"
    );
    kit.put(
        "site/styles/10-a.css",
        "p { background: url(bg.svg) }\np { background: url(none.svg) }\n",
    );
    kit.refused("styles/10-a.css, line 2", "none.svg is missing");
}

/// A PNG of `chunks`, each with a checksum unread here, between its first and its last one.
fn png(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut made = b"\x89PNG\r\n\x1a\n".to_vec();
    let whole = [&[(b"IHDR", &[0; 13][..])], chunks, &[(b"IEND", &[][..])]].concat();
    for (name, body) in whole {
        made.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
        made.extend([name, body, b"CCCC"].concat());
    }
    made
}

/// A site whose page shows `bytes` as the picture `name`.
fn shown(name: &str, bytes: impl AsRef<[u8]>) -> Kit {
    let image = format!("<img src=\"{{{{ @picture {name} }}}}\" alt=\"{{{{ dot }}}}\">");
    let kit = page(&image);
    kit.put(&format!("site/pictures/{name}"), bytes);
    kit
}

#[test]
fn hidden_parts_of_a_picture_are_refused() {
    let whole = png(&[(b"IDAT", b"a"), (b"pHYs", b"b")]);
    assert!(shown("a.png", &whole).make().is_ok());
    for name in [b"tEXt", b"eXIf", b"prVt"] {
        let why = format!("holds {}, which", String::from_utf8_lossy(name));
        shown("a.png", png(&[(name, b"a")])).refused("pictures/a.png", &why);
    }
    shown("a.png", [&whole[..], b"more"].concat())
        .refused("pictures/a.png", "goes on after its end");
    shown("a.png", &whole[..whole.len() - 12]).refused("pictures/a.png", "never ends");
}

#[test]
fn a_picture_of_another_kind_than_its_name_says_is_refused() {
    for name in ["a.png", "a.ttf", "a.woff2"] {
        shown(name, b"\xff\xd8\xff\xe1Exif").refused(&format!("pictures/{name}"), "is no ");
    }
}

#[test]
fn a_drawing_that_runs_loads_or_says_something_is_refused() {
    let bad = [
        ("<script>a()</script>", "<script> may not stand"),
        ("<foreignObject/>", "<foreignObject> may not stand"),
        ("<image href=\"//host/a.png\"/>", "<image> may not stand"),
        ("<path onload=\"a()\"/>", "onload may not stand"),
        ("<path style=\"fill: red\"/>", "style may not stand"),
        ("<use href=\"//host/a.png\"/>", "a place in the same"),
        ("<use href=\"#none\"/>", "no element has the id none"),
        ("<path fill=\"url(//host/a.svg)\"/>", "a place in the same"),
        ("<g>Hello</g>", "is typed here"),
        ("<path fill=\"&#64;\"/>", "is left over"),
    ];
    for (body, why) in bad {
        let drawing = SVG.replace("/>", &format!(">\n{body}\n</svg>"));
        shown("a.svg", drawing).refused("pictures/a.svg, line 2", why);
    }
    let fine = SVG.replace(
        "/>",
        " viewBox=\"0 0 8 8\"><!-- A note. --><linearGradient id=\"a\"><stop offset=\"1\"/></linearGradient>\
         <path id=\"b\" fill=\"url(#a)\" d=\"M8 0H3.2\"/><use href=\"#b\"/></svg>",
    );
    let kit = shown("a.svg", fine);
    assert!(kit.make().is_ok(), "{:?}", kit.make());
}

#[test]
fn an_id_in_a_drawing_that_holds_a_second_address_is_refused() {
    let drawing = SVG.replace(
        "/>",
        ">\n<mask id=\"a),url(//host/a.svg#b\"/><path mask=\"url(#a),url(//host/a.svg#b)\"/></svg>",
    );
    shown("a.svg", drawing).tells("pictures/a.svg, line 2", "is no id");
}

#[test]
fn a_drawings_notes_stay_out_of_the_page() {
    let drawing = |note: &str| SVG.replace("/>", &format!(">{note}<g/>{note}</svg>"));
    let noted = format!("<!-- By A Name -->{}", drawing("<!-- By\nA Name -->"));
    let made = shown("a.svg", noted).make().unwrap();
    let want = encode(drawing("").as_bytes());
    assert!(made.contains(&format!("base64,{want}\"")), "{made}");
}
