//! What the Settings window adds on its plate (SetHead.qml, SetRail.qml, SetPageHead.qml, SetRow.qml, SetWords.qml,
//! SetTile.qml, SetAbout.qml, SetKey.qml, SetSwitch.qml, SetCard.qml, SetItem.qml, SetFeatures.qml, SetBand.qml,
//! SetLangs.qml): names, the lit section and its icon, a hovered row, a row not live, a card's name, line, ring and
//! tick, a row's note, a tile's icon, a ticked row, a status band, a language's code and tag, Translate's badge and tip,
//! Native's sunken selector and Dolch's knob. Its rows at rest, keycaps, other switches, the footer's note and page
//! numbers take the panels', keys' and plate's pairs.

use super::{Drawn, worst};
use crate::Cap;
use crate::contrast::{WCAG_AA, WCAG_SHAPES, contrast};
use crate::rgba::Rgba;
use crate::view::LookView;

/// A section's name on the rail, the page's heading and the header's line, on the plate and under the pointer, in the
/// panels' ink, which is the keys' legend in every theme and `WindowText` in high contrast.
pub(super) const NAME: &str = "settings name on plate";
/// The lit section's name, on the selection tint; `HighlightText` on `Highlight` in high contrast.
pub(super) const LIT: &str = "settings lit section";
/// The lit section's icon and Native's bar beside it: the ring on Native, else the lit name's ink.
pub(super) const LIT_ICON: &str = "settings lit section icon";
/// A section's icon on the rail, on the plate and under the pointer.
pub(super) const ICON: &str = "settings section icon";
/// A row that opens or acts, under the pointer: its label and hint on the hover tint over the row's card.
pub(super) const ROW: &str = "settings row under the pointer";
/// A row not live: its hint or reason in the look's off ink, on the row's card.
pub(super) const OFF_HINT: &str = "settings hint of a row not live";
/// A segment of Native's sunken selector at rest: the legend on its well over the card. High contrast draws keycaps.
pub(super) const SEG: &str = "settings segment at rest";
/// The lit segment: the card's ink on the card.
pub(super) const SEG_LIT: &str = "settings lit segment";
/// A card's name on the card, as a theme's or a language key design's.
pub(super) const CARD: &str = "settings card name";
/// The dim line under a card's name, on the card.
pub(super) const CARD_LINE: &str = "settings card line";
/// The dim note under a row, as the Look page's, on the plate.
pub(super) const ASIDE: &str = "settings note under a row";
/// The chosen card's ring, between the plate outside it and the card inside.
pub(super) const CARD_RING: &str = "settings chosen card ring";
/// The chosen card's tick on its badge.
pub(super) const CHOSEN: &str = "settings chosen card tick";
/// Dolch's switch knob on its well while off, the plate darkened: its key face, or its edge in the legend's ink.
pub(super) const KNOB: &str = "settings switch knob off";
/// The knob on its well while on, in the on colour.
pub(super) const KNOB_ON: &str = "settings switch knob on";
/// A list row's tile icon on its tint over the row's card, in the selection's ink.
pub(super) const LIST_TILE: &str = "settings list tile icon";
/// The same tile icon on a ticked row, its tint over the selection tint.
pub(super) const TICKED_TILE: &str = "settings ticked list tile icon";
/// A ticked list row's words on the selection tint over the card.
pub(super) const PICKED: &str = "settings ticked list row";
/// A feature's status and a refused check, on the warning band; `HighlightText` on `Highlight` in high contrast.
pub(super) const STATUS: &str = "settings status band";
/// A language row's code on its chip, on any row; `ButtonText` on `ButtonFace` in high contrast.
pub(super) const CODE: &str = "settings language code";
/// The "your keyboard" tag on its tint over a row at rest or under the pointer, in the selection's ink: the mock-up's
/// `pop_muted` falls below 4.5:1 there in four of the six variants.
pub(super) const OWN: &str = "settings your keyboard tag";
/// The same tag on the chosen row.
pub(super) const OWN_ON: &str = "settings your keyboard tag chosen";
/// Translate's badge on the strip's picture.
pub(super) const BADGE: &str = "settings translate badge";
/// Translate's tip over the strip's picture: the panel's colours swapped.
pub(super) const TIP: &str = "settings translate tip";

/// The window's own pairs; in high contrast a section under the pointer takes `sel_ink`, checked as the plate's.
pub(super) fn settings(v: &LookView, out: &mut Vec<Drawn>) {
    let p = &v.palette;
    let plate = p.plate;
    let hot = if v.contrast {
        vec![plate]
    } else {
        vec![plate, p.pop_hover.on(plate)]
    };
    let lit = vec![p.pop_sel.on(plate)];
    let native = matches!(v.look.cap, Cap::Flat {}) && !v.contrast;
    let lit_icon = if native { p.ring } else { v.sel_ink };
    let row = vec![p.pop_hover.on(p.pop_bg)];
    out.push(worst(NAME, p.pop_ink, 1.0, &hot, WCAG_AA));
    out.push(worst(LIT, v.sel_ink, 1.0, &lit, WCAG_AA));
    out.push(worst(LIT_ICON, lit_icon, 1.0, &lit, WCAG_SHAPES));
    out.push(worst(ICON, p.legend_2_plate, 1.0, &hot, WCAG_SHAPES));
    out.push(worst(ROW, v.sel_ink, 1.0, &row, WCAG_AA));
    out.push(worst(OFF_HINT, v.off_ink, 1.0, &[p.pop_bg], WCAG_AA));
    out.push(worst(CARD, p.pop_ink, 1.0, &[p.pop_bg], WCAG_AA));
    out.push(worst(CARD_LINE, p.pop_muted, 1.0, &[p.pop_bg], WCAG_AA));
    out.push(worst(ASIDE, p.legend_2_plate, 1.0, &[plate], WCAG_AA));
    out.push(worst(
        CARD_RING,
        p.ring,
        1.0,
        &[plate, p.pop_bg],
        WCAG_SHAPES,
    ));
    out.push(worst(CHOSEN, p.badge_ink, 1.0, &[p.badge_bg], WCAG_SHAPES));
    lists(v, out);
    if native {
        let seg = vec![p.chip_bg.on(p.pop_bg)];
        out.push(worst(SEG, p.legend, 1.0, &seg, WCAG_AA));
        out.push(worst(SEG_LIT, p.pop_ink, 1.0, &[p.pop_bg], WCAG_AA));
    }
    if matches!(v.look.cap, Cap::Skirt { .. }) {
        knob(v, out);
    }
}

/// The lists' pairs: a row's tile icon, a ticked row's words and a status band's words.
fn lists(v: &LookView, out: &mut Vec<Drawn>) {
    let p = &v.palette;
    let band = if v.contrast { v.sel_ink } else { p.warn_ink };
    let tile = vec![p.pop_hover.on(p.pop_bg)];
    out.push(worst(LIST_TILE, v.sel_ink, 1.0, &tile, WCAG_SHAPES));
    let ticked = vec![p.pop_hover.on(p.pop_sel.on(p.pop_bg))];
    out.push(worst(TICKED_TILE, v.sel_ink, 1.0, &ticked, WCAG_SHAPES));
    out.push(worst(
        PICKED,
        v.sel_ink,
        1.0,
        &[p.pop_sel.on(p.pop_bg)],
        WCAG_AA,
    ));
    out.push(worst(STATUS, band, 1.0, &[p.warn], WCAG_AA));
    langs(v, out);
}

/// Translate into's pairs (SetBand.qml, SetLangs.qml): a row's code and tag at rest, hovered and chosen, the badge and
/// the tip. A row's words take the panels' pairs.
fn langs(v: &LookView, out: &mut Vec<Drawn>) {
    let p = &v.palette;
    let chosen = p.pop_sel.on(p.pop_bg);
    let rows = [
        p.pop_bg,
        p.pop_hover.on(p.pop_bg),
        chosen,
        p.pop_hover.on(chosen),
    ];
    let chips: Vec<Rgba> = rows.iter().map(|&r| p.chip_bg.on(r)).collect();
    let code = if v.contrast { p.legend } else { p.pop_ink };
    let tag = |rs: &[Rgba]| rs.iter().map(|&r| p.pop_hover.on(r)).collect::<Vec<_>>();
    out.push(worst(CODE, code, 1.0, &chips, WCAG_AA));
    out.push(worst(OWN, v.sel_ink, 1.0, &tag(&rows[..2]), WCAG_AA));
    out.push(worst(OWN_ON, v.sel_ink, 1.0, &tag(&rows[2..]), WCAG_AA));
    out.push(worst(BADGE, p.badge_ink, 1.0, &[p.badge_bg], WCAG_AA));
    out.push(worst(TIP, p.pop_bg, 1.0, &[p.pop_ink], WCAG_AA));
}

/// Dolch's knob on its well off and on: it reads as a shape by its face or its edge, whichever differs more.
fn knob(v: &LookView, out: &mut Vec<Drawn>) {
    let p = &v.palette;
    for (name, well) in [(KNOB, v.off_well), (KNOB_ON, p.on)] {
        let face = contrast(p.key, well) >= contrast(p.legend, well);
        let ink = if face { p.key } else { p.legend };
        out.push(worst(name, ink, 1.0, &[well], WCAG_SHAPES));
    }
}
