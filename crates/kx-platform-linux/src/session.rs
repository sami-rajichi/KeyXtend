//! The graphical session, read once at start (P15): X11 or Wayland, and GNOME, KDE or another desktop. Every window of
//! ours goes through X11, so a session with no X11 display, Wayland's Xwayland included, cannot run the app.

use serde::Deserialize;
use std::ffi::OsString;
use std::sync::LazyLock;
use thiserror::Error;

/// The session table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("session.toml");

/// The shipped table; a test proves it parses.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The variables that name the session and the values they hold.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    type_var: String,
    wayland: String,
    wayland_var: String,
    display_var: String,
    desktop_var: String,
    desktop_split: String,
    gnome: Vec<String>,
    kde: Vec<String>,
}

/// The display server the session runs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Server {
    /// An X server.
    X11,
    /// A Wayland compositor, with Xwayland for our windows.
    Wayland,
}

/// The desktop the session runs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Desktop {
    /// GNOME, with Mutter.
    Gnome,
    /// KDE Plasma, with `KWin`.
    Kde,
    /// Any other desktop, or none named.
    Other,
}

/// The session: its display server and its desktop.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// X11 or Wayland.
    pub server: Server,
    /// GNOME, KDE or another.
    pub desktop: Desktop,
}

/// Why the app cannot run in this session; plain words, as the app ends with them.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum SessionError {
    /// Neither a session type nor an X11 display is set.
    #[error("no graphical session was found: no X11 display (DISPLAY) is set")]
    NoDisplay,
    /// A Wayland session without Xwayland.
    #[error(
        "this Wayland session has no Xwayland (DISPLAY is not set), which KeyXtend's windows need"
    )]
    NoXWayland,
    /// The compiled-in table does not parse; a test proves it does.
    #[error("the session table does not read")]
    Table,
}

impl Session {
    /// The session this process runs in, from its environment.
    ///
    /// # Errors
    /// `SessionError` when there is no X11 display to draw on.
    pub fn read() -> Result<Self, SessionError> {
        Self::from_env(|name| std::env::var_os(name))
    }

    /// The session the variables `var` gives name; an empty variable counts as unset.
    ///
    /// # Errors
    /// `NoXWayland` for a Wayland session without an X11 display, `NoDisplay` for any other session without one.
    pub fn from_env(var: impl Fn(&str) -> Option<OsString>) -> Result<Self, SessionError> {
        let table = SHIPPED.as_ref().ok_or(SessionError::Table)?;
        let set = |name: &str| var(name).filter(|v| !v.is_empty());
        let kind = set(&table.type_var);
        let is = |want: &str| kind.as_ref().is_some_and(|k| *k == *want);
        let wayland = is(&table.wayland) || (kind.is_none() && set(&table.wayland_var).is_some());
        let server = if wayland {
            Server::Wayland
        } else {
            Server::X11
        };
        match (server, set(&table.display_var)) {
            (_, Some(_)) => {}
            (Server::Wayland, None) => return Err(SessionError::NoXWayland),
            (Server::X11, None) => return Err(SessionError::NoDisplay),
        }
        let desktop = set(&table.desktop_var).map_or(Desktop::Other, |names| {
            desktop_of(table, &names.to_string_lossy())
        });
        Ok(Self { server, desktop })
    }

    /// True when a window of ours surely hears that the pointer left it. An older Xwayland, as Ubuntu 24.04's, tells
    /// nothing when it goes on to a Wayland app's window.
    #[must_use]
    pub fn tells_leave(self) -> bool {
        self.server == Server::X11
    }
}

/// The desktops the variables `var` give name, the session's own first; none when unset.
pub(crate) fn desktops(var: impl Fn(&str) -> Option<OsString>) -> Vec<String> {
    let names = SHIPPED.as_ref().and_then(|t| {
        let names = var(&t.desktop_var)?;
        let names = names.to_string_lossy();
        let names = names.split(t.desktop_split.as_str());
        Some(names.filter(|n| !n.is_empty()).map(str::to_owned).collect())
    });
    names.unwrap_or_default()
}

/// The first desktop the colon-split `names` lists that the table knows; `Other` when none.
fn desktop_of(table: &Table, names: &str) -> Desktop {
    let known = |name: &str| {
        let has = |list: &[String]| list.iter().any(|n| n == name);
        if has(&table.gnome) {
            Some(Desktop::Gnome)
        } else if has(&table.kde) {
            Some(Desktop::Kde)
        } else {
            None
        }
    };
    names
        .split(table.desktop_split.as_str())
        .find_map(known)
        .unwrap_or(Desktop::Other)
}

#[cfg(test)]
mod tests;
