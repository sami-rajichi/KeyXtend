//! The display's top-level windows, in their order: as the window manager lists them, as the root holds them, and those
//! no manager manages.

use super::X;
use kx_platform::ui::UiError;
use x11rb::protocol::xproto::{ConnectionExt as _, MapState, Window};

impl X {
    /// The top-level windows, bottom to top: the window manager's list, else the root's children.
    ///
    /// # Errors
    /// `Refused` when the server will not say.
    pub(crate) fn stack(&self) -> Result<Vec<Window>, UiError> {
        let listed = self.longs(self.root, self.atoms.stacking)?;
        if !listed.is_empty() {
            return Ok(listed);
        }
        self.roots()
    }

    /// The root's own children, bottom to top: each window not shown yet, and each one no manager frames.
    ///
    /// # Errors
    /// `Refused` when the server will not say.
    pub(crate) fn roots(&self) -> Result<Vec<Window>, UiError> {
        Ok(self.reply(self.conn.query_tree(self.root))?.children)
    }

    /// Each top-level window, shown or not: the window manager's list, and the root's children, where a window is until
    /// it first shows.
    ///
    /// # Errors
    /// `Refused` when the server will not say.
    pub(crate) fn tops(&self) -> Result<Vec<Window>, UiError> {
        let mut all = self.stack()?;
        let more = self.roots()?.into_iter().filter(|w| !all.contains(w));
        let more: Vec<Window> = more.collect();
        all.extend(more);
        Ok(all)
    }

    /// The shown top-level windows that no window manager manages, bottom to top, asked about all at once; one gone
    /// meanwhile is left out.
    ///
    /// # Errors
    /// `Refused` when the server will not list the windows.
    pub(crate) fn free(&self) -> Result<Vec<Window>, UiError> {
        let all = self.roots()?;
        let ask = |&w: &Window| Some((w, self.conn.get_window_attributes(w).ok()?));
        let asked: Vec<_> = all.iter().filter_map(ask).collect();
        let free = asked.into_iter().filter_map(|(w, c)| {
            let a = self.reply(Ok(c)).ok()?;
            (a.override_redirect && a.map_state == MapState::VIEWABLE).then_some(w)
        });
        Ok(free.collect())
    }

    /// True when no window manager manages `win`, as X11 marks it (override-redirect).
    ///
    /// # Errors
    /// `Refused` when the window is gone or the server will not say.
    pub(crate) fn unmanaged(&self, win: Window) -> Result<bool, UiError> {
        Ok(self
            .reply(self.conn.get_window_attributes(win))?
            .override_redirect)
    }
}
