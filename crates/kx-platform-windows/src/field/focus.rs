//! The focus handler, made by windows-rs's `implement` macro: UI Automation calls it on threads of its own, for any
//! program that says it took the focus, and each call tells the watch's shared box, which asks Windows who has it.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use kx_platform::field::Shared;
use windows::Win32::UI::Accessibility::{
    IUIAutomationElement, IUIAutomationFocusChangedEventHandler,
    IUIAutomationFocusChangedEventHandler_Impl,
};
use windows::core::Ref;

use super::win::WinReader;
use glue::{Focus, Focus_Impl};

/// The handler's object alone, so the allow covers only the COM glue the macro writes for it.
mod glue {
    #![allow(
        unsafe_code,
        clippy::inline_always,
        clippy::ref_as_ptr,
        reason = "The `implement` macro writes the COM glue as unsafe code in its own style."
    )]

    use super::{Arc, IUIAutomationFocusChangedEventHandler, Shared, WinReader};
    use windows::core::implement;

    /// The handler's object: the shared box it tells, and the reader that asks which element has the focus. Its client
    /// lives in the multithreaded apartment, where UI Automation calls the handler.
    #[implement(IUIAutomationFocusChangedEventHandler)]
    pub(super) struct Focus {
        pub(super) shared: Arc<Shared>,
        pub(super) reader: WinReader,
    }
}

/// A focus handler that tells `shared` what `reader` finds.
pub(super) fn handler(
    shared: Arc<Shared>,
    reader: WinReader,
) -> IUIAutomationFocusChangedEventHandler {
    Focus { shared, reader }.into()
}

impl IUIAutomationFocusChangedEventHandler_Impl for Focus_Impl {
    /// Tells the shared box that an element says it took the focus; a panic in the module's callback never crosses COM.
    fn HandleFocusChangedEvent(
        &self,
        sender: Ref<IUIAutomationElement>,
    ) -> windows::core::Result<()> {
        if let Some(el) = sender.as_ref() {
            let tell = || self.shared.heard(&self.reader, el);
            let told = catch_unwind(AssertUnwindSafe(tell));
            if told.is_err() {
                tracing::warn!("the field watch's callback panicked");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
