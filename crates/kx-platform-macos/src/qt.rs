//! Qt's variable on macOS: without it Qt brings the app it starts in to the front, and our windows take no focus.

use kx_platform::ui::QtVars;
use serde::Deserialize;
use std::sync::LazyLock;

/// The Qt table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("qt.toml");

/// The shipped table; a test proves it parses.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The variable that keeps Qt from bringing us to the front, and its value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    var: String,
    value: String,
}

/// The variables Qt needs here; the caller has no say, as no run of ours may take the focus.
#[must_use]
pub fn qt_vars() -> QtVars {
    let row = |t: &'static Table| (t.var.as_str(), t.value.clone());
    QtVars {
        vars: SHIPPED.iter().map(row).collect(),
        theirs: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qt_is_told_to_leave_the_front_alone() {
        let vars = qt_vars();
        assert!(!vars.theirs);
        let [(name, value)] = &vars.vars[..] else {
            panic!("one variable: {vars:?}");
        };
        assert_eq!(*name, "QT_MAC_DISABLE_FOREGROUND_APPLICATION_TRANSFORM");
        // Qt takes an empty value for none.
        assert!(!value.is_empty());
    }
}
