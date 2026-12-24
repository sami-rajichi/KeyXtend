//! The Features page's rows (edge 16): one per feature the kernel posts, each with its tile's icon, its hint, its
//! switch, its note and Try again as its state allows, the row saying what is starting until the app answers. A
//! kept-off feature's Try again switches it on; a waiting one's retries its failed or unlisted provider, and one
//! waiting for a provider the user switched off says to switch it on.

use super::pages::{self, Placed};
use crate::I18n;
use crate::Request;
use crate::hub::Hub;
use crate::i18n::keys::{
    MODULE, SET_BLOCKED, SET_FAILED, SET_KEPT_OFF, SET_OFF, SET_ON, SET_SWITCH_REFUSED,
};
use kx_module_api::ModuleId;
use kx_module_api::page::Control;
use kx_module_api::ports::{Feature, FeatureState, SettingsDesk};
use kx_theme::SettingsIcons;
use serde::Serialize;

/// Why the app refused a feature's switch or Try again; its row names it until the next click on it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FeatureRefused {
    /// A run that saves nothing keeps it off.
    KeptOff,
    /// Its switch was refused.
    Switch,
    /// Its Try again was refused.
    Retry,
}

impl FeatureRefused {
    /// The note naming this reason.
    const fn note(self) -> &'static str {
        match self {
            Self::KeptOff => SET_KEPT_OFF,
            Self::Switch => SET_SWITCH_REFUSED,
            Self::Retry => SET_FAILED,
        }
    }

    /// Whether a row with these buttons names this reason: a refused Try again only where Try again shows.
    const fn shows(self, switch: bool, retry: bool) -> bool {
        match self {
            Self::Retry => retry,
            Self::Switch | Self::KeptOff => switch || retry,
        }
    }
}

/// One feature's row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Plain data for QML: each flag is one fact the row draws."
)]
pub(super) struct FeatureRow {
    /// The module's id, which a click sends back.
    pub id: &'static str,
    /// Its name, its tile's icon, and its hint when it has one.
    pub name: String,
    pub icon: String,
    pub hint: Option<String>,
    /// It is switched on, and its switch's word.
    pub on: bool,
    pub value: String,
    /// Its switch shows.
    pub switch: bool,
    /// Try again shows.
    pub retry: bool,
    /// Its Try again waits for the app's answer.
    pub starting: bool,
    /// Why it is not running, what is starting, or why the app refused the last click on it.
    pub note: Option<String>,
}

/// What a feature's row reads besides the feature: every feature posted, the texts, the theme's icons, and the
/// module its Try again starts while the app has not answered.
pub(super) struct Among<'a> {
    pub all: &'a [Feature],
    pub t: &'a I18n,
    pub icons: &'a SettingsIcons,
    pub starting: Option<ModuleId>,
}

/// `feature`'s row; a `refused` click's reason replaces its state's note where that click's button shows.
#[must_use]
pub(super) fn row(
    feature: &Feature,
    refused: Option<FeatureRefused>,
    cx: &Among<'_>,
) -> FeatureRow {
    let t = cx.t;
    let note = |key: &str| Some(t.text(key));
    let (on, switch, retry, note) = match feature.state {
        FeatureState::On => (true, true, false, None),
        FeatureState::Off => (false, true, false, None),
        FeatureState::KeptOff => (false, false, true, note(SET_KEPT_OFF)),
        FeatureState::Failed => (true, true, true, note(SET_FAILED)),
        FeatureState::Blocked => (false, false, false, note(SET_BLOCKED)),
        FeatureState::Waits(provider) => waits(provider, cx.all, t),
    };
    let refused = refused.filter(|r| r.shows(switch, retry));
    let note = refused.map(|r| t.text(r.note())).or(note);
    let id = feature.id.as_str();
    let starting = cx
        .starting
        .map(|m| t.set_starting(&t.name_of(MODULE, m.as_str())));
    FeatureRow {
        id,
        name: t.name_of(MODULE, id),
        icon: cx
            .icons
            .features
            .get(id)
            .unwrap_or(&cx.icons.lists.app)
            .clone(),
        hint: t.set_feature(id),
        on,
        value: t.text(if on { SET_ON } else { SET_OFF }),
        switch,
        retry: retry && starting.is_none(),
        starting: starting.is_some(),
        note: starting.or(note),
    }
}

/// A row waiting for `provider`: Try again shows when that one failed or is not listed, and one the user switched off
/// is named to switch on.
fn waits(provider: ModuleId, all: &[Feature], t: &I18n) -> (bool, bool, bool, Option<String>) {
    let name = t.name_of(MODULE, provider.as_str());
    match all.iter().find(|f| f.id == provider).map(|f| f.state) {
        Some(FeatureState::Off) => (true, true, false, Some(t.set_waits_off(&name))),
        Some(FeatureState::Failed) | None => (true, true, true, Some(t.set_waits(&name))),
        Some(_) => (true, true, false, Some(t.set_waits(&name))),
    }
}

/// The feature a button `placed` asks, when it does not run; `None` for a row that writes or whose owner is no feature.
#[must_use]
pub(super) fn idle(desk: &dyn SettingsDesk, placed: Placed<'_>) -> Option<Feature> {
    let asks = matches!(placed.row.control, Control::Button(_)) && placed.row.resets.is_none();
    let of = |f: &Feature| f.id == placed.owner.owner && f.state != FeatureState::On;
    desk.features().into_iter().find(|f| asks && of(f))
}

/// The words of a button whose feature, `feature`, does not run: it waits for it, and one switched off says to switch
/// it on.
#[must_use]
pub(super) fn idle_note(feature: &Feature, t: &I18n) -> String {
    let name = t.name_of(MODULE, feature.id.as_str());
    match feature.state {
        FeatureState::Off => t.set_waits_off(&name),
        _ => t.set_waits(&name),
    }
}

/// What Try again asks for `feature`, and the module it starts: a failed one starts again, a waiting one starts its
/// provider again, and a kept off one is switched on again.
#[must_use]
fn again(feature: &Feature) -> (Request, ModuleId) {
    match feature.state {
        FeatureState::Failed => (Request::Retry(feature.id), feature.id),
        FeatureState::Waits(provider) => (Request::Retry(provider), provider),
        _ => {
            let module = feature.id;
            (Request::SetEnabled { module, on: true }, module)
        }
    }
}

/// The reason the app gave for refusing the last click on `module`, if it did.
#[must_use]
pub(super) fn refusal(
    switched: &[(ModuleId, FeatureRefused)],
    module: ModuleId,
) -> Option<FeatureRefused> {
    switched.iter().find(|(m, _)| *m == module).map(|(_, r)| *r)
}

/// The module the Try again of the feature whose module is `id` starts, while the app has not answered it.
#[must_use]
pub(super) fn starting(started: &[(ModuleId, ModuleId)], id: ModuleId) -> Option<ModuleId> {
    started.iter().find(|(f, _)| *f == id).map(|(_, m)| *m)
}

impl Hub {
    /// Switches the feature whose module is `owner` on or off, when its row shows the switch; the click clears the
    /// reason a last refusal gave.
    pub(super) fn settings_switch(&self, owner: &str, on: bool) -> bool {
        let found = self.settings_feature(owner, |r| r.switch);
        found.is_some_and(|f| self.ask(Request::SetEnabled { module: f.id, on }))
    }

    /// Tries the feature whose module is `owner` again, when its row shows Try again; it shows as starting until the
    /// app answers. It is marked before the request goes, as the app may answer before `ask` returns.
    pub(super) fn settings_retry(&self, owner: &str) -> bool {
        let Some(feature) = self.settings_feature(owner, |r| r.retry) else {
            return false;
        };
        let (request, module) = again(&feature);
        let marked = (feature.id, module);
        self.window().starting.push(marked);
        let asked = self.ask(request);
        if !asked {
            self.window().starting.retain(|m| *m != marked);
        }
        asked
    }

    /// The feature whose module is `owner`, when its row `shows` the button clicked and no newer version saved the
    /// page's section (plan edge 4); it drops the reason a last refusal gave.
    fn settings_feature(
        &self,
        owner: &str,
        shows: impl Fn(&FeatureRow) -> bool,
    ) -> Option<Feature> {
        let t = self.i18n();
        let mut s = self.window();
        let page = s.spot.sub.as_ref().map(|o| o.owner);
        let newer =
            (s.desk.as_ref().zip(page)).is_some_and(|(d, o)| pages::newer(&d.sections(), o));
        if newer {
            return None;
        }
        let found = s
            .features
            .iter()
            .find(|f| f.id.as_str() == owner)
            .copied()?;
        let among = Among {
            all: &s.features,
            t: &t,
            icons: &self.themes.icons.settings,
            starting: starting(&s.starting, found.id),
        };
        if !shows(&row(&found, None, &among)) {
            return None;
        }
        s.switched.retain(|(m, _)| *m != found.id);
        Some(found)
    }
}
