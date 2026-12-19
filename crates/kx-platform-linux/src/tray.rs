//! The tray icon on Linux (P15, ADR-0019): a `StatusNotifierItem` the desktop's watcher shows, whose clicks open our own QML menu.
//! Its table, properties, picture, call mapping and introspection are pure and tested everywhere; the bus side is Linux-only.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux item serves these; tests cover them everywhere."
    )
)]

#[cfg(target_os = "linux")]
mod serve;
#[cfg(target_os = "linux")]
mod sni;

#[cfg(target_os = "linux")]
pub use sni::LinuxTray;

use kx_platform::ui::TrayImage;
use serde::Deserialize;
use std::fmt::Write as _;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("tray.toml");

/// Bytes per pixel, in a `TrayImage` and in the item's format.
const RGBA: usize = 4;

/// The shipped table; a test proves it reads, and one that does not leaves no tray.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The tray table (`tray.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    icon_px: u32,
    wait_ms: u64,
    codes: Codes,
    bus: Bus,
    watcher: Watcher,
    item: Item,
    props: Props,
    std: Std,
}

/// The refusal codes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    lost: i32,
    picture: i32,
}

/// The message bus's names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bus {
    name: String,
    path: String,
    interface: String,
    has_owner: String,
    owner_changed: String,
}

/// The watcher's names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Watcher {
    bus: String,
    path: String,
    interface: String,
    register: String,
}

/// The item's names and fixed values.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    path: String,
    interface: String,
    id: String,
    category: String,
    status: String,
    menu: String,
    new_icon: String,
    new_tip: String,
    new_title: String,
    methods: Vec<Method>,
}

/// One of the item's methods.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Method {
    name: String,
    args: Vec<String>,
    click: bool,
}

/// The item's property names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    category: String,
    id: String,
    title: String,
    status: String,
    icon_name: String,
    icon_pixmap: String,
    tool_tip: String,
    item_is_menu: String,
    menu: String,
}

/// The bus's standard interfaces and errors.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Std {
    properties: String,
    get: String,
    get_all: String,
    introspectable: String,
    introspect: String,
    peer: String,
    ping: String,
    unknown_method: String,
    unknown_property: String,
}

impl Table {
    /// The longest wait for the bus.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// True when the bus says `name` has the new owner `owner`: a watcher started, so the item registers again.
    fn rewatched(&self, name: &str, owner: &str) -> bool {
        name == self.watcher.bus && !owner.is_empty()
    }
}

/// A picture in the item's format: ARGB32 in network byte order, row by row from the top left.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pixmap {
    width: i32,
    height: i32,
    argb: Vec<u8>,
}

impl Pixmap {
    /// `image`'s straight RGBA pixels as alpha, red, green and blue; `None` for a side past the format's `i32`.
    fn new(image: &TrayImage) -> Option<Self> {
        let pixels = image.rgba().as_chunks::<RGBA>().0;
        let argb = pixels
            .iter()
            .flat_map(|&[r, g, b, a]| [a, r, g, b])
            .collect();
        Some(Self {
            width: i32::try_from(image.width()).ok()?,
            height: i32::try_from(image.height()).ok()?,
            argb,
        })
    }
}

/// What the item shows now: its picture, and its tooltip, which is also its title.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shown {
    pixmap: Pixmap,
    tip: String,
}

impl Shown {
    /// The item showing `image` with tooltip `tip`; `None` for a picture the format cannot hold.
    fn new(image: &TrayImage, tip: &str) -> Option<Self> {
        Some(Self {
            pixmap: Pixmap::new(image)?,
            tip: tip.to_owned(),
        })
    }
}

/// One property's value, in the bus's types.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    /// A string (`s`).
    Text(String),
    /// An object path (`o`).
    Path(String),
    /// A boolean (`b`).
    Flag(bool),
    /// Pictures, each a width, a height and its bytes (`a(iiay)`).
    Pixmaps(Vec<Pixmap>),
    /// A tooltip with this title, no icon of its own and no body (`(sa(iiay)ss)`).
    Tip(String),
}

/// The item's properties for what it shows: no themed icon, only the picture, and no menu of the item's own.
fn props<'t>(t: &'t Table, shown: &Shown) -> Vec<(&'t str, Value)> {
    let (p, i) = (&t.props, &t.item);
    let text = |s: &str| Value::Text(s.to_owned());
    let picture = Value::Pixmaps(vec![shown.pixmap.clone()]);
    vec![
        (p.category.as_str(), text(&i.category)),
        (p.id.as_str(), text(&i.id)),
        (p.title.as_str(), text(&shown.tip)),
        (p.status.as_str(), text(&i.status)),
        (p.icon_name.as_str(), Value::Text(String::new())),
        (p.icon_pixmap.as_str(), picture),
        (p.tool_tip.as_str(), Value::Tip(shown.tip.clone())),
        (p.item_is_menu.as_str(), Value::Flag(false)),
        (p.menu.as_str(), Value::Path(i.menu.clone())),
    ]
}

/// What a call to the item asks for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Heard {
    /// A click that opens our menu.
    Click,
    /// One of the item's methods that does nothing.
    Quiet,
    /// One property.
    Get,
    /// Every property.
    GetAll,
    /// The item's description.
    Introspect,
    /// A ping.
    Ping,
    /// Anything else, answered with an error.
    Unknown,
}

/// What a call of `member` on `interface` at `path` asks; a call with no interface names one of the item's methods.
fn heard(t: &Table, path: &str, interface: Option<&str>, member: &str) -> Heard {
    let s = &t.std;
    if interface == Some(s.peer.as_str()) && member == s.ping {
        return Heard::Ping;
    }
    if path != t.item.path {
        return Heard::Unknown;
    }
    match interface {
        Some(i) if i == s.properties && member == s.get => Heard::Get,
        Some(i) if i == s.properties && member == s.get_all => Heard::GetAll,
        Some(i) if i == s.introspectable && member == s.introspect => Heard::Introspect,
        Some(i) if i != t.item.interface => Heard::Unknown,
        _ => match t.item.methods.iter().find(|m| m.name == member) {
            Some(m) if m.click => Heard::Click,
            Some(_) => Heard::Quiet,
            None => Heard::Unknown,
        },
    }
}

/// The item's description in the bus's introspection format, which hosts read to learn that it takes `Activate`;
/// `typed` gives each property's name and its value's signature.
fn intro(t: &Table, typed: &[(&str, String)]) -> String {
    let i = &t.item;
    let mut xml = format!("<node><interface name=\"{}\">", i.interface);
    for m in &i.methods {
        let _ = write!(xml, "<method name=\"{}\">", m.name);
        for arg in &m.args {
            let _ = write!(xml, "<arg type=\"{arg}\" direction=\"in\"/>");
        }
        xml.push_str("</method>");
    }
    for signal in [&i.new_icon, &i.new_tip, &i.new_title] {
        let _ = write!(xml, "<signal name=\"{signal}\"/>");
    }
    for (name, kind) in typed {
        let _ = write!(
            xml,
            "<property name=\"{name}\" type=\"{kind}\" access=\"read\"/>"
        );
    }
    xml.push_str("</interface></node>");
    xml
}

#[cfg(test)]
mod tests;
