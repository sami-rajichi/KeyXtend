//! The source on KDE (P15): `KWin` says which of its layouts is in front, by its place in kxkbrc's list, and picks one.

use super::{LinuxLayouts, Listed, Name, Table};
use kx_module_api::ports::{LayoutId, SwitchError};

impl LinuxLayouts {
    /// The layout at the place `KWin` names in KDE's list; `None` when the list is not KDE's or `KWin` was not reached.
    pub(super) fn kde_front(&self, t: &'static Table) -> Option<LayoutId> {
        let Listed::Kde(list) = self.listed(t) else {
            return None;
        };
        let at = usize::try_from(self.parts.desk.kde_front(t)?).ok()?;
        list.get(at)?.as_ref().map(Name::id)
    }

    /// Asks `KWin` for `name` at its place in KDE's list; `None` when the list is not KDE's or `KWin` was not reached.
    pub(super) fn kde_pick(
        &self,
        t: &'static Table,
        listed: &Listed,
        name: &Name,
    ) -> Option<Result<(), SwitchError>> {
        let Listed::Kde(list) = listed else {
            return None;
        };
        let at = list.iter().position(|n| n.as_ref() == Some(name))?;
        let picked = self.parts.desk.kde_pick(t, u32::try_from(at).ok()?)?;
        Some(if picked {
            Ok(())
        } else {
            Err(SwitchError::Refused)
        })
    }
}
