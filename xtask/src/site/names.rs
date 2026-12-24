//! The elements and attributes a template may hold, and how each attribute's value is read. Anything not listed stops
//! the build, so nothing that loads, sends or runs gets in by accident; add a name here only if it does none of these.

mod drawing;

/// A drawing in a page, and the element that stands for another of its elements.
pub(super) const SVG: &str = "svg";
const USE: &str = "use";
/// The element whose content is data for the site's script.
pub(super) const SCRIPT: &str = "script";
/// The one type a template's script element has, which no browser runs.
pub(super) const DATA_TYPE: &str = "application/json";
/// The shell's elements around the page's head and its content.
pub(super) const HEAD: &str = "head";
pub(super) const BODY: &str = "body";
/// The picture element, and the attributes it needs.
pub(super) const IMG: &str = "img";
pub(super) const SRC: &str = "src";
pub(super) const ALT: &str = "alt";
pub(super) const TYPE: &str = "type";
/// An element's part in the page, and the part of a picture that says nothing.
pub(super) const ROLE: &str = "role";
pub(super) const DECORATION: &str = "presentation";
/// The element that gives the page its icon, how it says so, and the attribute with an address.
pub(super) const LINK: &str = "link";
pub(super) const REL: &str = "rel";
pub(super) const ICON: &str = "icon";
const HREF: &str = "href";
/// Elements whose words are read as they are, and those that already lead somewhere.
pub(super) const TITLE: &str = "title";
pub(super) const LEADS: &[&str] = &["a", "button", "summary"];
/// The headings, whose words name their own page.
pub(super) const HEADINGS: &[&str] = &["h1", "h2", "h3", "h4"];
/// What starts the attribute that gives a text's `<a name="…">` its address; the page never holds it.
pub(super) const MARKED: &str = "link-";
const META: &str = "meta";

/// Elements that hold nothing and are never closed.
pub(super) const VOID: &[&str] = &["br", "col", "hr", "img", "input", LINK, "meta", "wbr"];
/// Elements only the shell holds.
const SHELL: &[&str] = &["html", HEAD, BODY, LINK, META, TITLE];
/// Elements a page holds.
const PAGE: &[&str] = &[
    "a",
    "abbr",
    "article",
    "aside",
    "b",
    "bdi",
    "blockquote",
    "br",
    "button",
    "caption",
    "code",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "div",
    "dl",
    "dt",
    "em",
    "figcaption",
    "figure",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "header",
    "hr",
    "i",
    IMG,
    "input",
    "kbd",
    "label",
    "li",
    "main",
    "mark",
    "nav",
    "noscript",
    "ol",
    "output",
    "p",
    "q",
    SCRIPT,
    "section",
    "small",
    "span",
    "strong",
    "summary",
    "sup",
    SVG,
    "table",
    "tbody",
    "td",
    "th",
    "thead",
    "tr",
    "ul",
    "wbr",
];

/// Attributes only a machine reads, whose value may be typed.
const PLAIN: &[&str] = &[
    "aria-current",
    "aria-expanded",
    "aria-haspopup",
    "aria-hidden",
    "aria-live",
    "aria-pressed",
    "aria-selected",
    "autocomplete",
    "checked",
    "class",
    "colspan",
    "dir",
    "disabled",
    "height",
    "hidden",
    "hreflang",
    "lang",
    "name",
    "open",
    REL,
    ROLE,
    "rowspan",
    "scope",
    "spellcheck",
    "start",
    "tabindex",
    "target",
    TYPE,
    "width",
    "xmlns",
];
/// Attributes that name other elements by their ids.
const REFS: &[&str] = &[
    "aria-controls",
    "aria-describedby",
    "aria-labelledby",
    "for",
];
/// Attributes a person reads or hears.
const WORDS: &[&str] = &[
    ALT,
    "aria-description",
    "aria-label",
    "aria-valuetext",
    "placeholder",
    "title",
];
/// The `meta` names whose content only a browser reads.
const MACHINE_META: &[&str] = &["color-scheme", "referrer", "viewport"];
/// What an attribute for the site's script starts with.
const DATA: &str = "data-";

/// How an attribute's value is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The element's own id.
    Id,
    /// Ids of other elements.
    Refs,
    /// An address, or a place in the page.
    Link,
    /// A picture.
    Picture,
    /// A value of a drawing, which may name another element of the page.
    Drawing,
    /// The element of the page a drawing repeats.
    Place,
    /// Words a person reads.
    Words,
    /// A value only a machine reads.
    Plain,
    /// A value for the site's script.
    Data,
}

/// Where an element stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Shell,
    Page,
    /// Inside an `svg`.
    Drawing,
}

/// Whether `element` may stand at `place`.
pub(super) fn element(element: &str, place: Place) -> bool {
    match place {
        Place::Shell => PAGE.contains(&element) || SHELL.contains(&element),
        Place::Page => PAGE.contains(&element),
        Place::Drawing => drawing::ELEMENTS.contains(&element),
    }
}

/// How the value of `attr` on `element` at `place` is read, where `meta` is the value of the element's `name`; `None`
/// when no template may hold it.
pub(super) fn kind(element: &str, attr: &str, place: Place, meta: Option<&str>) -> Option<Kind> {
    let drawn = place == Place::Drawing || element == SVG;
    match attr {
        "id" => Some(Kind::Id),
        HREF if element == USE && drawn => Some(Kind::Place),
        _ if drawn && drawing::ATTRIBUTES.contains(&attr) => Some(Kind::Drawing),
        HREF if element == "a" => Some(Kind::Link),
        HREF if element == LINK => Some(Kind::Picture),
        SRC if element == IMG => Some(Kind::Picture),
        "content" if element == META => Some(match meta {
            Some(name) if MACHINE_META.contains(&name) => Kind::Plain,
            _ => Kind::Words,
        }),
        _ if REFS.contains(&attr) => Some(Kind::Refs),
        _ if WORDS.contains(&attr) => Some(Kind::Words),
        _ if PLAIN.contains(&attr) => Some(Kind::Plain),
        _ if attr.starts_with(DATA) => Some(Kind::Data),
        _ => None,
    }
}
