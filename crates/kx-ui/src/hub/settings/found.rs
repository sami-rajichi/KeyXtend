//! The apps open now, for Apps that need real key presses (edge 11): each visit to the list or its Add view, and each
//! window opening on them, asks the platform on a short-lived thread at `[ui] open_apps` rows, its icon waits and the
//! list tile's icon at the largest screen's scale; an answer for a view since left, opened again or closed is dropped.

use super::pages::Opened;
use crate::hub::Hub;
use kx_module_api::page::SubPage;
use kx_module_api::ports::{BASE_DPI, Pixels, physical};
use kx_platform::ui::{AppsAsk, OpenApp};
use kx_theme::assets::IMAGE_SCHEME;
use std::sync::Arc;
use std::time::Duration;

/// The fetch's thread.
const THREAD: &str = "kx-apps";
/// The icons' provider: QML draws `image://apps/<round>/<place>`.
pub(crate) const APP_ICONS: &str = "apps";
/// What parts an icon's id: the round, then the app's place in the answer.
const PART: char = '/';

/// The last fetch: its round, whether its answer is still out, and the apps it found.
#[derive(Default)]
pub(super) struct Found {
    round: u64,
    loading: bool,
    apps: Vec<OpenApp>,
}

impl Found {
    /// Starts a new round, its answer out when `asked`; the last answer goes, and one still out will be dropped.
    pub fn start(&mut self, asked: bool) -> u64 {
        self.round = self.round.wrapping_add(1);
        self.loading = asked;
        self.apps.clear();
        self.round
    }

    /// Keeps the answer of `round`; false, and it is dropped, when another round started since.
    pub fn put(&mut self, round: u64, apps: Vec<OpenApp>) -> bool {
        if round != self.round || !self.loading {
            return false;
        }
        (self.apps, self.loading) = (apps, false);
        true
    }

    /// The answer is still out.
    pub const fn loading(&self) -> bool {
        self.loading
    }

    /// The apps the last answer found, front first.
    pub fn apps(&self) -> &[OpenApp] {
        &self.apps
    }

    /// The URL of the icon of the app `id` found, in any letter case, when it has one.
    pub fn src(&self, id: &str) -> Option<String> {
        let place = self
            .apps
            .iter()
            .position(|a| a.id.eq_ignore_ascii_case(id))?;
        self.apps[place].icon.as_ref()?;
        Some(format!(
            "{IMAGE_SCHEME}://{APP_ICONS}/{}{PART}{place}",
            self.round
        ))
    }

    /// Icon `id`, `<round>/<place>`, of the answer kept for that round only.
    pub fn icon(&self, id: &str) -> Option<Pixels> {
        let (round, place) = id.split_once(PART)?;
        if round.parse::<u64>().ok()? != self.round {
            return None;
        }
        let place: usize = place.parse().ok()?;
        self.apps.get(place)?.icon.clone()
    }
}

impl Hub {
    /// Asks again when a click moved the window from `before` to another view.
    pub(super) fn settings_refetch(self: &Arc<Self>, before: Option<&Opened>) {
        let moved = self.window().spot.sub.as_ref() != before;
        if moved {
            self.settings_ask_apps();
        }
    }

    /// Starts a fetch when the window stands on the apps list or its Add view, else drops the last answer; either way
    /// an answer still out is dropped.
    pub(super) fn settings_ask_apps(self: &Arc<Self>) {
        let round = {
            let mut s = self.window();
            let asked = s.spot.sub.as_ref().is_some_and(|o| o.sub == SubPage::Apps);
            let round = s.found.start(asked);
            if !asked {
                return;
            }
            round
        };
        self.settings_fetch(round);
    }

    /// The icon `id` names, `<round>/<place>`, from the last answer; the apps' picture provider serves it.
    #[must_use]
    pub fn settings_app_icon(&self, id: &str) -> Option<Pixels> {
        self.window().found.icon(id)
    }

    /// Asks the platform for the apps open now on a thread of its own, which hands the answer of `round` back.
    fn settings_fetch(self: &Arc<Self>, round: u64) {
        let (most, icon_ms, list_ms) = {
            let s = &self.lock().settings;
            (s.open_apps, s.app_icon_wait_ms, s.app_list_wait_ms)
        };
        let ask = AppsAsk {
            most: usize::from(most),
            icon_px: self.icon_px(),
            icon_wait: Duration::from_millis(icon_ms.into()),
            list_wait: Duration::from_millis(list_ms.into()),
        };
        let (apps, hub) = (Arc::clone(&self.ports.apps), Arc::downgrade(self));
        let spawned = std::thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let found = apps.list(ask);
                if let Some(hub) = hub.upgrade() {
                    hub.settings_found(round, found);
                }
            });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "the open apps could not be asked");
            self.settings_found(round, Vec::new());
        }
    }

    /// Keeps the answer of `round` and wakes the view, unless the view moved on since.
    fn settings_found(&self, round: u64, apps: Vec<OpenApp>) {
        let kept = self.window().found.put(round, apps);
        if kept {
            self.settings_woken();
        }
    }

    /// The list tile's icon side in physical pixels on the screen of the largest scale, so no screen blurs it.
    fn icon_px(&self) -> u32 {
        let side = self.themes.shape.settings.lists.tile_px[3];
        let screens = self.ports.screens.work_areas();
        let dpi = screens.iter().map(|s| s.dpi).max().unwrap_or(BASE_DPI);
        u32::try_from(physical(f64::from(side), dpi)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::Redacted;

    fn app(id: &str) -> OpenApp {
        let icon = Pixels::new(1, 1, vec![0; 4], 1);
        OpenApp {
            id: id.into(),
            title: Redacted::new(id.into()),
            icon,
        }
    }

    #[test]
    fn an_answer_for_a_round_since_left_or_opened_again_is_dropped() {
        let mut found = Found::default();
        let first = found.start(true);
        let second = found.start(true);
        assert!(!found.put(first, vec![app("a.exe")]), "opened again");
        assert!(found.loading());
        assert!(found.put(second, vec![app("b.exe")]));
        assert!(!found.put(second, Vec::new()), "answered once");
        let third = found.start(false);
        assert!(!found.put(third, vec![app("c.exe")]), "left: nothing asked");
        assert!(found.apps().is_empty() && !found.loading());
    }

    #[test]
    fn an_icon_is_served_for_its_round_only() {
        let mut found = Found::default();
        let round = found.start(true);
        found.put(round, vec![app("a.exe"), app("B.exe")]);
        let src = found.src("b.EXE").unwrap();
        let id = src.rsplit_once(&format!("{APP_ICONS}/")).unwrap().1;
        assert!(found.icon(id).is_some());
        assert_eq!(found.src("nope.exe"), None);
        found.start(true);
        assert!(found.icon(id).is_none(), "a new round");
    }
}
