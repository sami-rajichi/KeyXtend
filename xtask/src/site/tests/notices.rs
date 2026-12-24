//! What the makers of the page's letters and signs ask to be said: their notices stand in the page itself, from the
//! files and the table the app's own come from.

use super::super::super::licences::Table;
use super::{Kit, SVG, page};

const TABLE: &str = "xtask/notices.toml";
const NOTICE: &str = "Copyright <c> A Maker & others\n\nYou may use it.\n";
/// Two fonts of one family, whose notices are the same.
const FAMILY: [&str; 2] = ["ibmplexsans", "ibmplexsansarabic"];

/// Adds the picture `name`, which the project keeps at `rel`.
fn keep(kit: &mut Kit, name: &str, rel: &str) {
    kit.put(rel, SVG);
    kit.config.pictures.insert(name.into(), rel.into());
}

/// A site that shows a sign of Lucide's, and says so.
fn signed() -> Kit {
    let mut kit = page("<img src=\"{{ @picture sign.svg }}\" alt=\"{{ dot }}\">{{ @notices }}");
    keep(&mut kit, "sign.svg", "assets/icons/lucide/sign.svg");
    kit.put("assets/icons/lucide/LICENSE", NOTICE);
    kit
}

#[test]
fn the_notice_of_a_sign_stands_in_the_page_as_its_maker_wrote_it() {
    let made = signed().make().unwrap();
    let text = "<pre lang=\"en\" dir=\"ltr\">Copyright &lt;c&gt; A Maker &amp; others\n\nYou may use it.</pre>";
    assert_eq!(made.matches(text).count(), 3, "{made}");
    let table = Table::load().unwrap();
    let lucide = table.parts.iter().find(|p| p.name.starts_with("Lucide"));
    let part = lucide.unwrap();
    let head = format!(
        "<h3 lang=\"en\" dir=\"ltr\">{}: {}</h3>",
        part.name, part.licence
    );
    assert_eq!(made.matches(&head).count(), 3, "{made}");
}

#[test]
fn parts_with_the_same_notice_share_it() {
    let mut kit = signed();
    for font in FAMILY {
        let name = format!("{font}.svg");
        keep(&mut kit, &name, &format!("assets/fonts/{font}/{name}"));
        kit.put(&format!("assets/fonts/{font}/OFL.txt"), "One notice.\n");
    }
    let shown =
        FAMILY.map(|f| format!("<img src=\"{{{{ @picture {f}.svg }}}}\" alt=\"{{{{ dot }}}}\">"));
    let sign = "<img src=\"{{ @picture sign.svg }}\" alt=\"{{ dot }}\">{{ @notices }}";
    kit.text("", &format!("{}{sign}", shown.concat()));
    let made = kit.make().unwrap();
    assert_eq!(made.matches("One notice.").count(), 3, "{made}");
    let head = "IBM Plex Sans, IBM Plex Sans Arabic: OFL-1.1</h3>";
    assert_eq!(made.matches(head).count(), 3, "{made}");
}

#[test]
fn our_own_drawings_need_no_notice() {
    let mut kit = page("<img src=\"{{ @picture own.svg }}\" alt=\"{{ dot }}\">");
    keep(&mut kit, "own.svg", "assets/icons/win-logo.svg");
    assert!(kit.make().is_ok(), "{:?}", kit.make());
}

#[test]
fn a_page_that_says_nothing_of_a_part_by_others_is_refused() {
    let kit = signed();
    kit.text(
        "",
        "<img src=\"{{ @picture sign.svg }}\" alt=\"{{ dot }}\">",
    );
    let faults = kit.make().unwrap_err();
    assert_eq!(
        faults,
        [format!(
            "{TABLE}: the page holds parts by others and no {{{{ @notices }}}}"
        )]
    );
}

#[test]
fn a_part_without_a_notice_is_refused() {
    let mut kit = signed();
    keep(&mut kit, "dot.svg", "assets/icons/nobodys/dot.svg");
    let faults = kit.make().unwrap_err();
    let why = "no part in the table names the notice of assets/icons/nobodys";
    assert_eq!(faults, [format!("{TABLE}: {why}")]);
    let kit = signed();
    kit.cut("assets/icons/lucide/LICENSE");
    let faults = kit.make().unwrap_err();
    assert!(
        faults[0].contains("no licence text for Lucide icons"),
        "{faults:?}"
    );
}
