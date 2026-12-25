//! The rows that take more slots than their own (ADR-0119): the window measures the words of every row of the list that
//! shows, as only it knows the fonts, and says which a slot would cut; the hub pages by what they need.

use super::State;
use super::pages::{self, Placed};
use super::rows::{self, RowView};
use crate::hub::{Hub, NULL, json};
use kx_module_api::ports::OwnerSection;
use serde::Deserialize;

/// A row that needs more than one slot, by its owner and key.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(super) struct Grown {
    owner: String,
    key: String,
    /// The slots it takes.
    pub slots: usize,
    /// Its control goes under its words, not beside them.
    pub under: bool,
}

/// What `placed` needs among `all`; `None` for a row that its own slots hold.
#[must_use]
pub(super) fn find<'a>(all: &'a [Grown], placed: &Placed<'_>) -> Option<&'a Grown> {
    let is = |g: &&Grown| g.key == placed.row.key && g.owner == placed.owner.owner.as_str();
    all.iter().find(is)
}

/// Every row of the list where `s` stands over `owners`; none on a sub-page that draws its own parts.
fn listed(cx: &rows::Cx<'_>, owners: &[OwnerSection], s: &State) -> Vec<RowView> {
    let own = s.spot.sub.as_ref().is_none_or(|o| o.sub.holds_rows());
    let placed = if own {
        pages::at(owners, &s.spot)
    } else {
        Vec::new()
    };
    placed.iter().map(|p| rows::row(cx, *p)).collect()
}

impl Hub {
    /// Every row of the list that shows as JSON, whatever page it is on, for the window to measure; `null` before the
    /// desk.
    #[must_use]
    pub fn settings_rows(&self) -> String {
        let rows =
            |cx: &rows::Cx<'_>, owners: &[OwnerSection], s: &State| json(&listed(cx, owners, s));
        self.settings_read(rows).unwrap_or_else(|| NULL.to_owned())
    }

    /// The window measured the rows of `settings_rows`: `needs` holds those that need more slots, as JSON. True when
    /// that is new, and the window then reads its view again. What does not read warns and changes nothing.
    pub fn settings_grow(&self, needs: &str) -> bool {
        let Ok(grown) = serde_json::from_str::<Vec<Grown>>(needs) else {
            tracing::warn!("QML sent rows that need more slots, which do not read");
            return false;
        };
        let mut s = self.window();
        let new = s.grown != grown;
        s.grown = grown;
        new
    }
}
