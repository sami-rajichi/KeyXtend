//! The keys whose role alone sets their state: a later key, a mouse mode, the Shortcuts and Power keys, and the fill,
//! Dictation and Snip keys, each dimmed with a tip while its module is not running (ADR-0037 decision 2, ADR-0076).

use super::{DIM, KeyState, PREP, REC, StateInput, assist, layer, paint, power};
use crate::geom::KeyBox;
use crate::spec::{KeyKind, Role};
use kx_module_api::ports::{FillLive, SnipLit, VoiceLit};

/// The fill key's tip while the vault module is not running: "Quick-fill is off".
pub const FILL_OFF_TIP: &str = "tip.fill-off";
/// The Dictation key's tip while the voice module is not running: "Dictation is off".
pub const VOICE_OFF_TIP: &str = "tip.voice-off";
/// The Snip key's tip while the snip module is not running: "Screen snip is off".
pub const SNIP_OFF_TIP: &str = "tip.snip-off";
/// The Dictation key's name while the microphone starts, which readers hear in place of its own.
pub const PREP_NAME: &str = "voice.preparing";

/// Key `k`'s state when its role alone sets it: a later key, a mouse mode, the Shortcuts, Power, stopped fill,
/// Dictation or Snip key.
pub(super) fn role_state(i: &StateInput<'_>, k: &KeyBox) -> Option<KeyState> {
    match k.role {
        Role::Later => Some(KeyState {
            dim: true,
            paint: DIM,
            ..KeyState::default()
        }),
        Role::Assist(a) => Some(assist::assist_state(i.assist, a, k.kind)),
        Role::Layer => Some(layer::layer_key(i.layer, k.kind)),
        Role::Power => Some(power::power_key(i.power, k.kind)),
        Role::Fill => fill_key(i.fill),
        Role::Voice => Some(voice_key(i.voice, k.kind)),
        Role::Snip => Some(snip_key(i.snip, k.kind)),
        _ => None,
    }
}

/// A key whose module is not running: dimmed, and `tip` says what is off.
fn off(tip: &'static str) -> KeyState {
    KeyState {
        dim: true,
        paint: DIM,
        tip: Some(tip),
        ..KeyState::default()
    }
}

/// The Snip key of `kind` under light `lit`: on, in a turned-on side key's paint, while a capture runs.
fn snip_key(lit: SnipLit, kind: KeyKind) -> KeyState {
    if lit == SnipLit::Gone {
        return off(SNIP_OFF_TIP);
    }
    let on = lit == SnipLit::On;
    KeyState {
        on,
        paint: paint(kind, on),
        ..KeyState::default()
    }
}

/// The fill key while the vault module is in state `s`; `None` while it runs, as its open panel then lights it.
fn fill_key(s: FillLive) -> Option<KeyState> {
    (!s.live).then(|| off(FILL_OFF_TIP))
}

/// The Dictation key of `kind` under light `lit`: on and red while the microphone is open, amber with its preparing
/// name while it starts.
fn voice_key(lit: VoiceLit, kind: KeyKind) -> KeyState {
    let paint = match lit {
        VoiceLit::Gone => return off(VOICE_OFF_TIP),
        VoiceLit::Off => paint(kind, false),
        VoiceLit::Prep => PREP,
        VoiceLit::Rec => REC,
    };
    KeyState {
        on: lit == VoiceLit::Rec,
        lit,
        spoken: (lit == VoiceLit::Prep).then_some(PREP_NAME),
        paint,
        ..KeyState::default()
    }
}
