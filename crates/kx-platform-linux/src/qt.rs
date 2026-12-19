//! Qt's platform on Linux (ADR-0074): every window goes through X11, natively or through Xwayland, unless the caller
//! picked a platform itself, as a test that runs offscreen does. The app reads the pick before Qt's harden clears it.

use kx_platform::ui::QtVars;
use serde::Deserialize;
use std::sync::LazyLock;

/// The Qt table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("qt.toml");

/// The shipped table; a test proves it parses.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The variable that names Qt's platform, and the platform every window goes through.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    var: String,
    platform: String,
}

/// The variables Qt needs here, from this process's environment; call it before Qt's harden clears them.
#[must_use]
pub fn qt_vars() -> QtVars {
    vars(|name| std::env::var(name).ok())
}

/// The variables Qt needs when `caller` gives the environment: the caller's platform when it set one, else X11's.
#[must_use]
pub fn vars(caller: impl Fn(&str) -> Option<String>) -> QtVars {
    let Some(table) = SHIPPED.as_ref() else {
        return QtVars::default();
    };
    let value = caller(&table.var).filter(|v| !v.is_empty());
    let theirs = value.as_ref().is_some_and(|v| *v != table.platform);
    QtVars {
        vars: vec![(
            table.var.as_str(),
            value.unwrap_or_else(|| table.platform.clone()),
        )],
        theirs,
    }
}

#[cfg(test)]
mod tests;
