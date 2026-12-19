//! Typing, layouts, the mouse hook, scrolling, shortcuts and the power dialog, where the system has none yet.

use super::NOT_BUILT;
use kx_module_api::Redacted;
use kx_module_api::ports::{
    HookConfig, HookError, HookRun, InjectError, InputInjector, KeyChars, KeyName, LangFacts,
    LayoutId, LayoutSource, PointerEngine, PointerHook, PowerDialog, PowerError, Scan,
    ScrollConfig, ScrollError, ScrollRun, ScrollTarget, ShortcutError, ShortcutId, ShortcutInfo,
    Shortcuts, SwitchError, TextRoute,
};

/// Nothing went out, as no event was made.
const NONE_SENT: InjectError = InjectError::Refused { sent: 0, total: 0 };

/// Types nothing: each tap, chord and text is refused, and no app is known in front.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoInjector;

impl InputInjector for NoInjector {
    fn tap(&self, _: Scan) -> Result<(), InjectError> {
        Err(NONE_SENT)
    }

    fn chord(&self, _: &[Scan], _: Scan) -> Result<(), InjectError> {
        Err(NONE_SENT)
    }

    fn text(&self, _: &Redacted<String>, _: TextRoute) -> Result<(), InjectError> {
        Err(NONE_SENT)
    }

    fn target_app(&self) -> Option<String> {
        None
    }

    fn front_window(&self) -> Option<u64> {
        None
    }
}

/// No layout is installed, so every key types nothing and no switch can be asked.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLayouts;

impl LayoutSource for NoLayouts {
    fn installed(&self) -> Vec<LayoutId> {
        Vec::new()
    }

    fn foreground(&self) -> Option<LayoutId> {
        None
    }

    fn keys(&self, _: LayoutId, scans: &[Scan]) -> Vec<KeyChars> {
        vec![KeyChars::default(); scans.len()]
    }

    fn facts(&self, _: LayoutId) -> LangFacts {
        LangFacts::default()
    }

    fn caps_on(&self) -> bool {
        false
    }

    fn types_any(&self, _: LayoutId, _: Scan, _: &[Scan]) -> bool {
        false
    }

    fn request(&self, _: LayoutId) -> Result<(), SwitchError> {
        Err(SwitchError::NotInstalled)
    }
}

/// No mouse hook can be installed.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPointerHook;

impl PointerHook for NoPointerHook {
    fn start(
        &self,
        _: Box<dyn PointerEngine>,
        _: HookConfig,
    ) -> Result<Box<dyn HookRun>, HookError> {
        Err(HookError::Refused(NOT_BUILT))
    }
}

/// No scroll run can start.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoScroll;

impl ScrollTarget for NoScroll {
    fn open(&self, _: ScrollConfig) -> Result<Box<dyn ScrollRun>, ScrollError> {
        Err(ScrollError::Refused)
    }
}

/// Knows no shortcut and no clipboard-history chord, so the layer's pages skip every id.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoShortcuts;

impl Shortcuts for NoShortcuts {
    fn known(&self) -> Vec<ShortcutInfo> {
        Vec::new()
    }

    fn send(&self, _: &ShortcutId, _: &[Scan]) -> Result<(), ShortcutError> {
        Err(ShortcutError::Unknown)
    }

    fn is_history(&self, _: &[Scan], _: Scan) -> bool {
        false
    }

    fn history_keys(&self) -> Option<Vec<KeyName>> {
        None
    }
}

/// No system shell shows a power dialog.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPower;

impl PowerDialog for NoPower {
    fn open(&self) -> Result<(), PowerError> {
        Err(PowerError::Unavailable)
    }
}
