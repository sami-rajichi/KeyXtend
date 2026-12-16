//! The macOS injector: each plan posted with Core Graphics, which needs the user's Accessibility permission, asked once
//! at start. Caps Lock is a lock in the keyboard driver, so it is switched there, not posted.
#![allow(
    unsafe_code,
    reason = "One Core Graphics call takes a raw text pointer; it says why it is sound."
)]

use super::{Event, Op, TABLE, events, keys, taps, unicode};
use crate::caps;
use crate::front;
use crate::keycodes::{Code, KEYCODES, Keycodes, Kind};
use crate::layouts::{self, Layouts, Seen, Tis};
use kx_module_api::Redacted;
use kx_module_api::ports::{InjectError, InputInjector, Scan, TextRoute};
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
    CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
    CGPreflightPostEventAccess, CGRequestPostEventAccess,
};
use std::sync::Arc;

/// The key code a text event carries; its own text wins over it.
const NO_KEY: Code = 0;
/// The PC scan code of Caps Lock.
const CAPS_LOCK: Scan = Scan::new(0x3A);

/// Types into the app in front with Core Graphics.
pub struct MacInjector {
    layouts: Arc<Layouts<Tis>>,
}

impl MacInjector {
    /// The injector over the process's one set of layouts; it asks the user to allow typing when they have not yet.
    #[must_use]
    pub fn new() -> Self {
        if !CGPreflightPostEventAccess() && !CGRequestPostEventAccess() {
            tracing::warn!("macOS does not let KeyXtend type yet; allow it in Accessibility");
        }
        Self {
            layouts: layouts::shared(),
        }
    }

    /// The shared reads, and the codes of `scans` on this keyboard; `Refused` when a key has no place on macOS.
    fn codes(&self, scans: &[Scan]) -> Result<(&'static Keycodes, Vec<Code>), InjectError> {
        let none = InjectError::Refused {
            sent: 0,
            total: 2 * scans.len(),
        };
        let table = KEYCODES.as_ref().ok_or(none)?;
        let iso = self.layouts.seen().iso;
        let each = scans.iter().map(|&s| table.code(s, iso).ok_or(none));
        Ok((table, each.collect::<Result<_, _>>()?))
    }

    /// The plan of `text` by `route` on the layout in front.
    fn plan(
        table: &Keycodes,
        seen: &Seen,
        text: &str,
        route: TextRoute,
    ) -> Result<Vec<Op>, InjectError> {
        let map = &seen.typing().ok_or(InjectError::Unmappable)?.map;
        match route {
            TextRoute::Keys => keys(table, map, text),
            TextRoute::Unicode => {
                let units = TABLE.as_ref().ok_or(InjectError::Unmappable)?.units;
                unicode(table, map, text, units)
            }
        }
    }
}

impl Default for MacInjector {
    fn default() -> Self {
        Self::new()
    }
}

impl InputInjector for MacInjector {
    fn tap(&self, key: Scan) -> Result<(), InjectError> {
        if key == CAPS_LOCK {
            return caps::toggle().ok_or(InjectError::Refused { sent: 0, total: 1 });
        }
        self.chord(&[], key)
    }

    fn chord(&self, held: &[Scan], key: Scan) -> Result<(), InjectError> {
        let scans: Vec<Scan> = held.iter().copied().chain([key]).collect();
        let (table, codes) = self.codes(&scans)?;
        let Some((&key, held)) = codes.split_last() else {
            return Ok(());
        };
        post(&events(table, taps(held, key)))
    }

    fn text(&self, text: &Redacted<String>, route: TextRoute) -> Result<(), InjectError> {
        let (table, _) = self.codes(&[])?;
        let ops = Self::plan(table, &self.layouts.seen(), text.expose(), route)?;
        post(&events(table, ops))
    }

    fn target_app(&self) -> Option<String> {
        front::app_name()
    }

    fn front_window(&self) -> Option<u64> {
        front::window()
    }
}

/// Posts `plan` where the keyboard's own events enter.
///
/// # Errors
/// `Refused` with nothing sent without the user's permission, or with how much went when an event could not be made.
pub(crate) fn post(plan: &[Event]) -> Result<(), InjectError> {
    let total = plan.len();
    let cut = |sent| InjectError::Refused { sent, total };
    if !CGPreflightPostEventAccess() {
        return Err(cut(0));
    }
    let source = source().ok_or(cut(0))?;
    for (sent, event) in plan.iter().enumerate() {
        let made = match &event.op {
            Op::Down(code) => vec![made(&source, *code, true, event.flags)],
            Op::Up(code) => vec![made(&source, *code, false, event.flags)],
            Op::Text(text) => [true, false]
                .map(|down| typed(&source, text.expose(), down))
                .into(),
        };
        for e in made {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&*e.ok_or(cut(sent))?));
        }
    }
    Ok(())
}

/// Where our events come from: the hardware's state, and no pause of the user's own mouse after each event, which Core
/// Graphics makes by default.
fn source() -> Option<CFRetained<CGEventSource>> {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)?;
    CGEventSource::set_local_events_suppression_interval(Some(&source), 0.0);
    Some(source)
}

/// One key event with the modifier `flags` of its plan; its other flags, such as Caps Lock's and an arrow's, stay.
fn made(source: &CGEventSource, code: Code, down: bool, flags: u64) -> Option<CFRetained<CGEvent>> {
    let event = CGEvent::new_keyboard_event(Some(source), code, down)?;
    let table = KEYCODES.as_ref()?;
    let held = Kind::ALL.iter().filter_map(|&k| table.key_of(k));
    let ours = held
        .filter_map(|k| table.modifier(k))
        .fold(0, |all, m| all | m.flags());
    let kept = CGEvent::flags(Some(&event)).bits() & !ours;
    CGEvent::set_flags(Some(&event), CGEventFlags::from_bits_retain(kept | flags));
    Some(event)
}

/// One half of a press that carries `text`, with no modifier.
fn typed(source: &CGEventSource, text: &str, down: bool) -> Option<CFRetained<CGEvent>> {
    let event = made(source, NO_KEY, down, 0)?;
    let units: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: the pointer and the length name `units`, which lives past the call; the event copies them.
    unsafe {
        CGEvent::keyboard_set_unicode_string(
            Some(&event),
            units.len().try_into().ok()?,
            units.as_ptr(),
        );
    }
    Some(event)
}
