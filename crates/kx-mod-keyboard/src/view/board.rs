//! The board as the UI draws it at one size, with the shortcuts layer hidden: each key's cell, names and icon, which
//! keys are dimmed or repeat, and the rules and times the UI reads with it.

use super::{BoardView, DPAD_NAME, DpadView, KeyView, LABEL_PREFIX, LATER_TIP, NAME_PREFIX};
use crate::geom::{KeyBox, board};
use crate::settings::{KeyboardSettings, LangKey};
use crate::sizer::Limits;
use crate::spec::{BoardSpec, KeyKind, Role};
use kx_module_api::HostOs;
use std::collections::HashSet;

/// The Cycle design's globe, by its `icons.toml` key.
pub const CYCLE_ICON: &str = "lang.cycle";
/// The List design's chevron, by its `icons.toml` key.
pub const LIST_ICON: &str = "lang.list";

/// The board of `spec` at `size` on `host`, with the rules and design of `settings`; with repeat off, no key repeats,
/// and with the side block off, it has no side keys and no pad.
#[must_use]
pub fn board_view(
    spec: &BoardSpec,
    settings: &KeyboardSettings,
    size: f64,
    host: HostOs,
) -> BoardView {
    let b = board(&spec.shown(settings.side), 0.0, size);
    let dpad = settings.side.then_some(DpadView {
        area: b.dpad,
        name: DPAD_NAME,
    });
    let repeating = if settings.repeat {
        spec.repeating()
    } else {
        HashSet::new()
    };
    let key = |k: &KeyBox| key_view(k, settings.lang_key, repeating.contains(&k.id), host);
    BoardView {
        size,
        preset: Limits::of(settings).preset_of(size),
        presets: settings.presets.clone(),
        relabel_ms: settings.relabel_ms,
        repeat_delay_ms: settings.repeat_delay_ms,
        repeat_every_ms: settings.repeat_every_ms,
        lang_key: settings.lang_key,
        bubble_corner: settings.bubble_corner,
        plate: b.plate,
        bar: b.bar,
        dpad,
        layer: false,
        keys: b.keys.iter().map(key).collect(),
    }
}

/// Key `k` as the board draws it on `host`, with the language key in design `style`; it repeats while held when
/// `repeat`.
fn key_view(k: &KeyBox, style: LangKey, repeat: bool, host: HostOs) -> KeyView {
    let text = |prefix: &str| Some(format!("{prefix}{}", k.id));
    let (icon, label, name) = match k.kind {
        KeyKind::Char => (None, None, None),
        KeyKind::Space => (None, None, text(NAME_PREFIX)),
        KeyKind::Lang => (lang_icon(style), None, text(NAME_PREFIX)),
        _ => (
            Some(host.key_icon(&k.id)),
            text(LABEL_PREFIX),
            text(NAME_PREFIX),
        ),
    };
    let dim = k.role == Role::Later;
    KeyView {
        id: k.id.clone(),
        kind: k.kind,
        row: k.row,
        side: k.kind == KeyKind::Act,
        cell: k.cell,
        icon,
        label,
        name,
        icon_only: false,
        dots: false,
        checkable: matches!(
            k.role,
            Role::Latch(_)
                | Role::Caps
                | Role::Assist(_)
                | Role::Layer
                | Role::Clip
                | Role::Fill
                | Role::Voice
                | Role::Snip
        ),
        dim,
        tip: dim.then_some(LATER_TIP),
        repeat,
        steps: Vec::new(),
    }
}

/// The language key's icon in design `style`: the Carousel shows names only.
fn lang_icon(style: LangKey) -> Option<String> {
    match style {
        LangKey::Carousel => None,
        LangKey::Cycle => Some(CYCLE_ICON.to_owned()),
        LangKey::List => Some(LIST_ICON.to_owned()),
    }
}
