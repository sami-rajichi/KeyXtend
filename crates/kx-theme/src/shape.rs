//! `shape.toml`: sizes the three themes share, from the mock-up's structure CSS, in pixels at size 1.

use serde::{Deserialize, Serialize};

use crate::extras::{
    BadgeShape, CaptionShape, ChipsShape, ListShape, MenuShape, NoticeShape, PanelShape, RingShape,
    TrayShape,
};

mod check;
mod clip;
mod fill;
mod settings;
mod settings_page;
mod snip;
mod snip_sizes;
mod voice;
mod whole;

pub use clip::ClipShape;
pub use fill::FillShape;
pub use settings::{MiniFill, MiniKey, SettingsCards, SettingsShape};
pub use settings::{SettingsLangs, SettingsLists, SettingsPreview, SettingsTiles};
pub use settings_page::{SettingsControls, SettingsPage};
pub use snip::SnipShape;
pub use voice::VoiceShape;
pub use whole::{BackdropShape, DimShape, DotsShape, WidthShape};

/// Top-bar buttons (`.tb`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BarShape {
    /// Button width and height.
    pub button_px: [f32; 2],
    /// Icon size.
    pub icon_px: f32,
    /// Text size of the S, M and L buttons.
    pub label_px: f32,
    /// Their weight while another size is shown.
    pub weight: u16,
    /// Their weight while their size is shown.
    pub lit_weight: u16,
    /// Corner radius as a share of the key radius.
    pub radius_share: f32,
    /// Gap between items.
    pub gap_px: f32,
    /// The lit size's mark under its letter: width, height and gap above the button's bottom.
    pub mark_px: [f32; 3],
}

/// Suggestion chips (`.chip`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ChipShape {
    /// Height.
    pub height_px: f32,
    /// Side padding.
    pub pad_px: f32,
    /// Text size, Latin and Arabic.
    pub font_px: [f32; 2],
    /// Text weight.
    pub weight: u16,
    /// Icon size.
    pub icon_px: f32,
    /// Gap between icon and text.
    pub gap_px: f32,
}

/// Legends, icons and texts on keys (`.lg`, `.lg2`, `.lg3`, `.ico`, `.sp`, `.sub`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LegendShape {
    /// Second and third legend sizes as shares of the main one.
    pub corner_scale: [f32; 2],
    /// Corner legends' distance in from the face: the top one's from the top, the bottom one's from the bottom, and
    /// both from their side.
    pub corner_px: [f32; 3],
    /// Weight of the corner legends.
    pub corner_weight: u16,
    /// Icon size on main and side keys.
    pub icon_px: [f32; 2],
    /// Gap between an icon and a text beside it.
    pub gap_px: f32,
    /// Space bar text size, Latin and Arabic.
    pub space_px: [f32; 2],
    /// Space bar side padding.
    pub space_pad_px: f32,
    /// Side padding a named key's label keeps on its cap.
    pub label_pad_px: f32,
    /// The smallest size a label shrinks to, not scaled with the keyboard.
    pub label_min_px: f32,
}

/// The LED dot (`.led`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LedShape {
    /// Diameter.
    pub size_px: f32,
    /// Distance from the cap's top and right edges.
    pub inset_px: f32,
}

/// The language key's carousel (`.car`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LangShape {
    /// Gap between names.
    pub gap_px: f32,
    /// Size and opacity of the side names.
    pub side: [f32; 2],
    /// Weight of the side names.
    pub side_weight: u16,
    /// Current name size, Latin and Arabic.
    pub font_px: [f32; 2],
    /// Current name weight.
    pub weight: u16,
    /// A click on this share of the key, from the left, goes back a layout.
    pub back_share: f32,
    /// Gap between the Cycle and List designs' icon, name and dots (`.lk`).
    pub icon_gap_px: f32,
    /// The Cycle design.
    pub cycle: CycleShape,
    /// The List design.
    pub list: ListKeyShape,
}

/// The language key's Cycle design (`.cyc`): the globe and the name, beside its dots (`Shape::dots`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CycleShape {
    /// Globe icon size.
    pub icon_px: f32,
    /// Globe icon opacity.
    pub icon_share: f32,
}

/// The language key's List design (`.lst`): the name and a chevron that opens the list.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListKeyShape {
    /// Chevron size.
    pub icon_px: f32,
    /// Chevron opacity.
    pub icon_share: f32,
}

/// The D-pad's one grid turn, in degrees: it sets the arrows on the axes, where another turn puts "up" on a diagonal and
/// overlaps the boxes readers find the arrows by.
const DPAD_TURN: f32 = 45.0;

/// `DPAD_TURN`, for serde.
const fn dpad_turn() -> f32 {
    DPAD_TURN
}

/// The D-pad (`.dpad`).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DpadShape {
    /// Gap between the four arrows.
    pub gap_px: f32,
    /// Arrow icon size.
    pub icon_px: f32,
    /// Where each arrow sits across the ring of arrows, from the hub's edge (0) to the pad's edge (1).
    pub reach: f32,
    /// Hub inset, as a share of the pad.
    pub hub: f32,
    /// Stop button inset, as a share of the pad.
    pub stop: f32,
    /// Stop icon size.
    pub stop_icon_px: f32,
    /// Turn of the arrow grid, in degrees: `DPAD_TURN`, set here and never read from the file.
    #[serde(skip_deserializing, default = "dpad_turn")]
    pub turn_deg: f32,
    /// Stop's speed dots under its icon: diameter.
    pub dot_px: f32,
    /// Gap between the dots, and between them and the icon.
    pub dot_gap_px: f32,
    /// Opacity of a dot whose speed is not on.
    pub dot_off: f32,
}

/// Pointer feedback (`.down`) and the move ring.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PressShape {
    /// A pressed cap moves down this far.
    pub sink_px: f32,
    /// And shrinks to this share.
    pub scale: f32,
    /// The ring around a keyboard being moved or resized.
    pub ring_px: f32,
}

/// Tooltips with a button's name.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TipShape {
    /// Text size.
    pub font_px: f32,
    /// Text weight.
    pub weight: u16,
    /// Padding at the top and bottom, and at the sides.
    pub pad_px: [f32; 2],
    /// Corner radius.
    pub radius_px: f32,
    /// Gap between the tooltip and its button.
    pub gap_px: f32,
}

/// The resize corner and test strip (not in the mock-up), and the minimise bubble.
#[allow(
    clippy::struct_field_names,
    reason = "every shape size names its unit, pixels here"
)]
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExtraShape {
    /// Resize corner diameter and icon size.
    pub corner_px: [f32; 2],
    /// Bubble diameter, icon size, and inset from the screen corner (mock-up `.kb-bubble`).
    pub bubble_px: [f32; 3],
    /// Test strip height, gap above it, padding and text size.
    pub strip_px: [f32; 4],
}

/// Every shared size.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    /// Top-bar buttons.
    pub bar: BarShape,
    /// Suggestion chips.
    pub chip: ChipShape,
    /// Key legends and texts.
    pub legend: LegendShape,
    /// The LED.
    pub led: LedShape,
    /// The language key.
    pub lang: LangShape,
    /// One dot per layout on the Cycle design and per page under the Next key.
    pub dots: DotsShape,
    /// The D-pad.
    pub dpad: DpadShape,
    /// Pointer feedback.
    pub press: PressShape,
    /// Tooltips.
    pub tip: TipShape,
    /// The resize corner, the bubble and the test strip.
    pub extra: ExtraShape,
    /// Hairline borders: panel and tooltip edges, the corner's rim and dividers.
    pub line: WidthShape,
    /// The selection strip's keycaps.
    pub chips: ChipsShape,
    /// The dictation bar's status and words.
    pub caption: CaptionShape,
    /// Snip's capture windows and editor, from `snip.toml`.
    pub snip: SnipShape,
    /// The Settings window, from `settings.toml`.
    pub settings: SettingsShape,
    /// The Arabic test panel.
    pub panel: PanelShape,
    /// The hold ring.
    pub ring: RingShape,
    /// The mode badge beside the pointer.
    pub badge: BadgeShape,
    /// Keys that come in a later version.
    pub dim: DimShape,
    /// The hover outline in high contrast, drawn in Highlight inside the key, and a preparing key's ring just inside it.
    pub hc_outline: WidthShape,
    /// The outline around the scroll pad's target, drawn inside its box by four thin windows.
    pub outline: WidthShape,
    /// The plate over a system backdrop.
    pub backdrop: BackdropShape,
    /// The notice banner.
    pub notice: NoticeShape,
    /// The tray menu.
    pub menu: MenuShape,
    /// The language list panel.
    pub list: ListShape,
    /// The tray icon's drawing.
    pub tray: TrayShape,
    /// The clipboard panel.
    pub clip: ClipShape,
    /// Quick-fill.
    pub fill: FillShape,
    /// The dictation bar and the Voice panel's own parts.
    pub voice: VoiceShape,
}

/// The checked sizes in `text`.
pub(crate) fn parse(text: &str) -> Result<Shape, String> {
    let s: Shape = toml::from_str(text).map_err(|e| e.to_string())?;
    s.check()?;
    Ok(s)
}

#[cfg(test)]
mod tests;
