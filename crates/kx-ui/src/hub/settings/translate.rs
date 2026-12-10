//! Translate into (P13): a band with the strip as it will look, Translate aimed at the chosen language, then
//! the opening row's owner's languages as radio rows in the user's order, a page at a time. A click picks one and
//! queues the row's value as any change does; logs never name a language.

use super::State;
use super::pages::{self, Placed};
use super::rows::{Cx, shown_values};
use crate::hub::Hub;
use crate::hub::sel::{Cap, Ordered, caps, ordered};
use crate::i18n::keys::{SEL_NAME, SET_YOURS};
use kx_module_api::Offer;
use kx_module_api::page::{ChoiceSource, SubPage};
use kx_module_api::ports::{OwnerSection, SelChip};
use serde::Serialize;
use std::ops::Range;
use toml::Value;

/// The page as the window draws it.
#[derive(Serialize)]
pub(super) struct TranslateView {
    band: Band,
    rows: Vec<LangRow>,
}

/// The band: the strip's name, the row's hint, and the strip's keycaps with Translate's badge and tip.
#[derive(Serialize)]
struct Band {
    title: String,
    hint: String,
    caps: Vec<Cap>,
}

/// One language: its code, the code in capitals, its name in itself and in the keyboard's language, the tag that marks
/// one of the keyboard's own, and whether it is the one chosen.
#[derive(Serialize)]
struct LangRow {
    code: String,
    badge: String,
    own: String,
    name: String,
    yours: String,
    on: bool,
}

/// The row that opened the Translate page shown at `s`, if it shows.
fn opened<'a>(owners: &'a [OwnerSection], s: &State) -> Option<Placed<'a>> {
    let o = s
        .spot
        .sub
        .as_ref()
        .filter(|o| o.sub == SubPage::Translate)?;
    pages::find(owners, o.owner.as_str(), &o.key)
}

/// The languages the opening row's owner offers.
fn offers(placed: Placed<'_>) -> &[Offer] {
    placed.owner.offers.get(ChoiceSource::Langs)
}

/// The offered code chosen now, over the changes that wait, matched in any letter case; `None` while none is or the
/// owner no longer offers it.
fn chosen(placed: Placed<'_>, s: &State) -> Option<String> {
    let values = shown_values(placed, &s.pending.over(placed.owner.owner));
    let code = values.get(&placed.row.key).and_then(Value::as_str)?;
    let offer = offers(placed)
        .iter()
        .find(|o| o.value.eq_ignore_ascii_case(code))?;
    Some(offer.value.clone())
}

/// How many rows the Translate page shown at `s` pages; none on any other page.
pub(super) fn count(owners: &[OwnerSection], s: &State) -> usize {
    opened(owners, s).map_or(0, |p| offers(p).len())
}

/// The Translate page shown at `s`, its rows in range `on`; `None` on any other page.
pub(super) fn view(
    cx: &Cx<'_>,
    owners: &[OwnerSection],
    s: &State,
    on: Range<usize>,
) -> Option<TranslateView> {
    let placed = opened(owners, s)?;
    let (t, chosen) = (cx.t, chosen(placed, s));
    let all = ordered(offers(placed), cx.layouts);
    let row = |o: &Ordered<'_>| LangRow {
        code: o.offer.value.clone(),
        badge: o.offer.value.to_ascii_uppercase(),
        own: o.offer.name.clone(),
        name: t
            .target(&o.offer.value)
            .unwrap_or_else(|| o.offer.name.clone()),
        yours: if o.yours {
            t.text(SET_YOURS)
        } else {
            String::new()
        },
        on: chosen.as_deref() == Some(o.offer.value.as_str()),
    };
    let band = Band {
        title: t.text(SEL_NAME),
        hint: t.set_hint(placed.row.section, &placed.row.key),
        caps: caps(&SelChip::ALL, chosen.as_deref(), true, t),
    };
    Some(TranslateView {
        band,
        rows: all.get(on).unwrap_or_default().iter().map(row).collect(),
    })
}

impl Hub {
    /// Picks the language with code `code` on the Translate page and queues it; false when the page does not show, the
    /// owner does not offer it, it is chosen already, or a newer version saved the section.
    pub(super) fn settings_lang(&self, code: &str) -> bool {
        let mut guard = self.window();
        let s = &mut *guard;
        let (Some(desk), Some(clock)) = (s.desk.clone(), s.clock.clone()) else {
            return false;
        };
        let owners = desk.sections();
        let Some(placed) = opened(&owners, s) else {
            return false;
        };
        let offered = offers(placed).iter().any(|o| o.value == code);
        let fresh = chosen(placed, s).as_deref() != Some(code);
        if !offered || !fresh || pages::newer(&owners, placed.owner.owner) {
            return false;
        }
        let (owner, key) = (placed.owner.owner, placed.row.key.clone());
        s.queue(
            &*desk,
            owner,
            key,
            Value::String(code.to_owned()),
            clock.now(),
        )
    }
}
