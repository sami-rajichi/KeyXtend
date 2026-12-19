//! The absent injector, layouts, mouse hook, scroll target, shortcuts and power dialog.

use crate::absent::{
    NOT_BUILT, NoInjector, NoLayouts, NoPointerHook, NoPower, NoScroll, NoShortcuts,
};
use kx_module_api::ports::{
    HookConfig, HookError, InjectError, InputInjector, KeyChars, LangFacts, LayoutId, LayoutSource,
    PointerAct, PointerEngine, PointerEvent, PointerHook, PowerDialog, PowerError, Scan,
    ScrollConfig, ScrollError, ScrollTarget, ShortcutError, ShortcutId, Shortcuts, SwitchError,
    TextRoute,
};
use kx_module_api::{Mono, Redacted};

/// Nothing sent of nothing made.
const NONE_SENT: InjectError = InjectError::Refused { sent: 0, total: 0 };
/// Any key.
const KEY: Scan = Scan::new(0x1E);

#[test]
fn the_injector_types_nothing_and_knows_no_app() {
    let text = Redacted::new("secret".to_owned());
    assert_eq!(NoInjector.tap(KEY), Err(NONE_SENT));
    assert_eq!(NoInjector.chord(&[KEY], KEY), Err(NONE_SENT));
    assert_eq!(NoInjector.text(&text, TextRoute::Unicode), Err(NONE_SENT));
    assert_eq!(
        (NoInjector.target_app(), NoInjector.front_window()),
        (None, None)
    );
}

#[test]
fn no_layout_is_installed_and_each_key_types_nothing() {
    let id = LayoutId::default();
    assert!(NoLayouts.installed().is_empty() && NoLayouts.foreground().is_none());
    assert_eq!(
        NoLayouts.keys(id, &[KEY, KEY]),
        vec![KeyChars::default(); 2]
    );
    assert_eq!(NoLayouts.facts(id), LangFacts::default());
    assert!(!NoLayouts.caps_on() && !NoLayouts.types_any(id, KEY, &[]));
    assert_eq!(NoLayouts.request(id), Err(SwitchError::NotInstalled));
}

/// An engine that drops nothing and asks for nothing.
struct Idle;

impl PointerEngine for Idle {
    fn on(&mut self, _: PointerEvent, _: Mono, _: &mut Vec<PointerAct>) -> bool {
        false
    }

    fn settle(&mut self, _: Mono, _: &mut Vec<PointerAct>) {}

    fn deadline(&self) -> Option<Mono> {
        None
    }

    fn has_notes(&self) -> bool {
        false
    }

    fn release(&mut self, _: &mut Vec<PointerAct>) {}

    fn max_acts(&self) -> usize {
        0
    }
}

#[test]
fn no_mouse_hook_starts_and_no_scroll_run_opens() {
    let hook = HookConfig {
        health_ms: 0,
        health_slack_ms: 0,
        echo_ms: 0,
    };
    let started = NoPointerHook.start(Box::new(Idle), hook);
    assert_eq!(started.err(), Some(HookError::Refused(NOT_BUILT)));
    let scroll = ScrollConfig {
        check_ms: 0,
        read_ms: 0,
        edge_px: 0,
    };
    assert_eq!(NoScroll.open(scroll).err(), Some(ScrollError::Refused));
}

#[test]
fn no_shortcut_is_known_or_sent_and_no_power_dialog_shows() {
    let copy = ShortcutId::new("copy").unwrap();
    assert!(NoShortcuts.known().is_empty());
    assert_eq!(NoShortcuts.send(&copy, &[]), Err(ShortcutError::Unknown));
    assert!(!NoShortcuts.is_history(&[KEY], KEY));
    assert_eq!(NoShortcuts.history_keys(), None);
    assert_eq!(NoPower.open(), Err(PowerError::Unavailable));
}
