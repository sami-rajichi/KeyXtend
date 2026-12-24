//! What lets the picture tool film Snip: its windows stay in every capture, which the product keeps them out of, and nobody
//! listens to the keys while the made-up ground lies there.

use kx_module_api::ports::Rect;
use kx_platform::ui::{
    EscWatch, FocusToken, OnEsc, OnScale, UiError, WatchGuard, Watched, WindowGuard,
};
use std::sync::Arc;
use std::time::Duration;

/// The system's guard, but that it keeps no window out of a capture.
pub struct Seen(pub Arc<dyn WindowGuard>);

impl WindowGuard for Seen {
    fn guard_own(&self, spare: &[&str], top: Option<&str>) -> Result<usize, UiError> {
        self.0.guard_own(spare, top)
    }

    fn shape(&self, title: &str, rects: &[Rect]) -> Result<(), UiError> {
        self.0.shape(title, rects)
    }

    fn lift_alone(&self, title: &str) -> Result<(), UiError> {
        self.0.lift_alone(title)
    }

    fn watch_entries(&self, title: &str) -> Result<Watched, UiError> {
        self.0.watch_entries(title)
    }

    fn unwatch_entries(&self, title: &str) {
        self.0.unwatch_entries(title);
    }

    fn lay_under(&self, title: &str, under: &str) -> Result<(), UiError> {
        self.0.lay_under(title, under)
    }

    fn lay_low(&self, title: &str) -> Result<(), UiError> {
        self.0.lay_low(title)
    }

    fn mark_pages(&self, title: &str) -> Result<(), UiError> {
        self.0.mark_pages(title)
    }

    fn shield(&self, _: &str, _: bool) -> Result<(), UiError> {
        Ok(())
    }

    fn last_front(&self) -> Option<FocusToken> {
        self.0.last_front()
    }

    fn give_back(&self, keep: Option<&str>) {
        self.0.give_back(keep);
    }

    fn cap_lifts(&self, max: u32, window: Duration) {
        self.0.cap_lifts(max, window);
    }

    fn on_scale(&self, told: OnScale) {
        self.0.on_scale(told);
    }
}

/// Hears no key.
pub struct Deaf;

impl EscWatch for Deaf {
    fn watch(&self, _: OnEsc) -> Result<WatchGuard, UiError> {
        Ok(WatchGuard::new(|| {}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_platform_fake::{FakeWindowGuard, GuardCall};

    #[test]
    fn no_window_leaves_the_captures_and_the_rest_goes_to_the_systems_guard() {
        let own = Arc::new(FakeWindowGuard::new(1));
        let seen = Seen(own.clone());
        assert_eq!(seen.shield("snip", true), Ok(()));
        assert!(own.shielded().is_empty() && own.calls().is_empty());
        assert_eq!(seen.lay_low("snip"), Ok(()));
        assert!(matches!(&*own.calls(), [GuardCall::LayLow(title)] if title == "snip"));
        assert!(Deaf.watch(Box::new(|| {})).is_ok());
    }
}
