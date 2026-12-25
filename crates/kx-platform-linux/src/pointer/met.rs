//! What a start met on its way to the mice (ADR-0100): the steps that take one, and why none was had. It knows no
//! kernel, only its codes, so tests drive it with steps of their own.

use super::Table;
use kx_module_api::ports::HookError;

/// Takes one listed device by its three steps: open it, make its copy, then grab it, false while something on it is
/// down. `None` for one that does not point, or was pulled out meanwhile.
///
/// # Errors
/// The kernel's code for a mouse that is there but was not had.
pub(super) fn had<D, C>(
    t: &Table,
    open: impl FnOnce() -> Result<Option<D>, i32>,
    copy: impl FnOnce(&D) -> Result<C, i32>,
    grab: impl FnOnce(&D) -> Result<bool, i32>,
) -> Result<Option<(D, C, bool)>, i32> {
    let Some(dev) = there(t, open())?.flatten() else {
        return Ok(None);
    };
    let copy = copy(&dev)?;
    let Some(ours) = there(t, grab(&dev))? else {
        return Ok(None);
    };
    Ok(Some((dev, copy, ours)))
}

/// A step's answer; `None` once the device was pulled out.
fn there<T>(t: &Table, step: Result<T, i32>) -> Result<Option<T>, i32> {
    match step {
        Err(code) if t.refused.gone.contains(&code) => Ok(None),
        step => step.map(Some),
    }
}

/// The mice a scan met but did not have, by the kernel's codes.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Met {
    /// The system would not let us open one, or make its copy.
    denied: Option<i32>,
    /// One was not had for another reason, as when another program holds it.
    missed: Option<i32>,
}

impl Met {
    /// Notes the kernel's `code` for a mouse that was not had.
    pub(super) fn note(&mut self, t: &Table, code: i32) {
        let seen = if t.refused.denied.contains(&code) {
            &mut self.denied
        } else {
            &mut self.missed
        };
        *seen = Some(code);
    }

    /// Why a start that has no mouse failed: the setup is due while the system refused, a mouse was met but not had, or
    /// there is none.
    pub(super) fn refusal(self, setup_due: bool) -> HookError {
        match self.denied.or(self.missed) {
            Some(_) if setup_due && self.denied.is_some() => HookError::Setup,
            Some(code) => HookError::Refused(code),
            None => HookError::NoMouse,
        }
    }
}
