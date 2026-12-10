//! The order an owner's languages show in, on the Translate page and as a question's answers: the app's
//! languages first, then the keyboard's other layouts' languages in its order, then the rest of the list in its own.

use crate::i18n::{LANGS, TAG_SEPARATORS};
use kx_module_api::Offer;

/// One language in the user's order: the owner's offer, and whether one of the keyboard's layouts is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::hub) struct Ordered<'a> {
    pub offer: &'a Offer,
    pub yours: bool,
}

/// `offers` in the user's order, `layouts` being the keyboard's layouts' languages in its order; each shows once, and a
/// language the list lacks is skipped.
#[must_use]
pub(in crate::hub) fn ordered<'a>(offers: &'a [Offer], layouts: &[String]) -> Vec<Ordered<'a>> {
    let apps = LANGS.iter().map(|l| l.tag);
    let first = apps.chain(layouts.iter().map(String::as_str));
    let mut places: Vec<usize> = Vec::with_capacity(offers.len());
    for tag in first {
        if let Some(at) = offers.iter().position(|o| same(&o.value, tag))
            && !places.contains(&at)
        {
            places.push(at);
        }
    }
    let rest: Vec<usize> = (0..offers.len())
        .filter(|at| !places.contains(at))
        .collect();
    places.extend(rest);
    let yours = |o: &Offer| layouts.iter().any(|l| same(&o.value, l));
    let at = |i: usize| {
        offers.get(i).map(|offer| Ordered {
            offer,
            yours: yours(offer),
        })
    };
    places.into_iter().filter_map(at).collect()
}

/// True when tags `a` and `b` name one language: their first parts match in any letter case.
fn same(a: &str, b: &str) -> bool {
    let first = |tag: &str| {
        tag.split(TAG_SEPARATORS)
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    first(a).eq_ignore_ascii_case(&first(b))
}

#[cfg(test)]
mod tests;
