//! What an owner offers its sourced lists (ADR-0063): each value with its own name, by source, so the Settings window
//! lists an owner's sites or languages without depending on the owner.

use super::SettingsSpec;
use super::page::ChoiceSource;

/// One value a sourced list offers: the value saved and its own name, as a site's id and name, or a language's code
/// and its name in itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The value a pick saves.
    pub value: String,
    /// Its name, which needs no translation.
    pub name: String,
}

/// An owner's list for `source`, in its order; empty for a source it does not fill.
pub type Offers = fn(ChoiceSource) -> Vec<Offer>;

/// Every list an owner offers, by source, each read once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offered(Vec<(ChoiceSource, Vec<Offer>)>);

impl Offered {
    /// The lists `spec` offers, each source asked once; none when it offers none.
    #[must_use]
    pub fn of(spec: &SettingsSpec) -> Self {
        let Some(offers) = spec.offers else {
            return Self::default();
        };
        ChoiceSource::ALL
            .into_iter()
            .map(|s| (s, offers(s)))
            .collect()
    }

    /// The list for `source`, in its owner's order; empty when it has none.
    #[must_use]
    pub fn get(&self, source: ChoiceSource) -> &[Offer] {
        let found = self.0.iter().find(|(s, _)| *s == source);
        found.map_or(&[], |(_, list)| list.as_slice())
    }
}

/// Lists gathered by source, as a reader that holds them already has them; an empty list is dropped.
impl FromIterator<(ChoiceSource, Vec<Offer>)> for Offered {
    fn from_iter<I: IntoIterator<Item = (ChoiceSource, Vec<Offer>)>>(lists: I) -> Self {
        Self(
            lists
                .into_iter()
                .filter(|(_, list)| !list.is_empty())
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests;
