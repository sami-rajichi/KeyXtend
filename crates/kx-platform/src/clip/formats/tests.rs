use super::*;

/// A made-up system's names, two for text and one for each other kind.
struct Table([Vec<String>; 5]);

impl Table {
    fn new() -> Self {
        let row = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect();
        Self([
            row(&["files"]),
            row(&["html"]),
            row(&["rtf"]),
            row(&["text", "old-text"]),
            row(&["png"]),
        ])
    }

    fn formats(&self, number: impl Fn(&str) -> Option<u32>) -> Option<Formats> {
        let [files, html, rtf, text, png] = &self.0;
        let names = Names {
            files,
            html,
            rtf,
            text,
            png,
        };
        Formats::of(&names, number)
    }
}

/// The number of each name, and of one the table does not know.
fn number(name: &str) -> Option<u32> {
    let all = [
        "files",
        "html",
        "rtf",
        "text",
        "old-text",
        "png",
        "app's own",
    ];
    let at = all.iter().position(|&n| n == name)?;
    u32::try_from(at + 1).ok()
}

fn held(names: &[&str]) -> Vec<u32> {
    names.iter().map(|n| number(n).unwrap()).collect()
}

fn formats() -> Formats {
    Table::new().formats(number).unwrap()
}

#[test]
fn a_copy_is_read_once_per_kind_from_its_first_known_format() {
    let held = held(&["old-text", "text", "html", "png", "app's own"]);
    let want = |kind, name| Want {
        kind,
        format: number(name).unwrap(),
    };
    let picked = vec![
        want(Kind::Html, "html"),
        want(Kind::Text, "text"),
        want(Kind::Image(ImageCodec::Png), "png"),
    ];
    assert_eq!(formats().pick(&held), picked);
    assert_eq!(formats().text(&held), number("text"));
}

#[test]
fn a_file_list_goes_alone_though_its_names_come_as_text_too() {
    let files = Want {
        kind: Kind::Files,
        format: number("files").unwrap(),
    };
    assert_eq!(formats().pick(&held(&["text", "files", "rtf"])), [files]);
}

#[test]
fn a_copy_of_unknown_formats_alone_gives_nothing() {
    assert_eq!(formats().pick(&held(&["app's own"])), []);
    assert_eq!(formats().text(&held(&["app's own"])), None);
}

#[test]
fn a_name_the_system_will_not_number_gives_no_formats() {
    let none = Table::new().formats(|n| number(n).filter(|_| n != "html"));
    assert!(none.is_none());
}
