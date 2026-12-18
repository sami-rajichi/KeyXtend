//! The accessibility elements of other apps on macOS (P15, ADR-0088): what an element is, the text in it, and when the
//! focus or the caret moves. The table is tested everywhere; every call needs the Accessibility permission the user
//! gave for typing.

#[cfg(target_os = "macos")]
mod ears;
#[cfg(target_os = "macos")]
mod element;

#[cfg(target_os = "macos")]
pub(crate) use ears::{Ears, Rang, wake};
#[cfg(target_os = "macos")]
pub(crate) use element::{Element, secure_input, set_wait};

use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("ax.toml");

/// The shipped table; a test proves it reads, and without it no element is read.
pub(crate) static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// Apple's names and codes, and which apps are closed or have to be woken.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    pub names: Names,
    notices: Notices,
    pub roles: Roles,
    closed: Apps,
    codes: Codes,
    wake: Vec<Wake>,
}

/// The attributes' names.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Names {
    pub focused: String,
    pub role: String,
    pub subrole: String,
    pub value: String,
    pub selection: String,
    pub text: String,
}

/// The names of the focus notices, and of the moved caret's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Notices {
    names: Vec<String>,
    caret: String,
}

/// The roles of the boxes that hold text, and the password box's subrole.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Roles {
    pub text: Vec<String>,
    pub password: String,
}

/// Apps by bundle id.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Apps {
    apps: Vec<String>,
}

/// The refusals with a meaning of their own.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    late: Vec<i32>,
    none: Vec<i32>,
}

/// An attribute that makes an app tell its elements; without a list, every app is asked.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wake {
    attribute: String,
    apps: Option<Vec<String>>,
}

impl Table {
    /// Whether `app`'s boxes are never read; one without a bundle id is told apart from none.
    pub(crate) fn closed(&self, app: &str) -> bool {
        named(&self.closed.apps, app)
    }

    /// The attributes that make `app` tell its elements.
    fn wakes(&self, app: &str) -> impl Iterator<Item = &str> {
        let asks = move |w: &&Wake| w.apps.as_ref().is_none_or(|apps| named(apps, app));
        self.wake.iter().filter(asks).map(|w| w.attribute.as_str())
    }
}

/// Whether `app` is one of `apps`; bundle ids ignore case.
fn named(apps: &[String], app: &str) -> bool {
    apps.iter().any(|a| a.eq_ignore_ascii_case(app))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> &'static Table {
        SHIPPED
            .as_ref()
            .expect("the shipped accessibility table reads")
    }

    #[test]
    fn every_name_and_code_is_there_and_no_code_means_two_things() {
        let t = table();
        let n = &t.names;
        let names = [
            &n.focused,
            &n.role,
            &n.subrole,
            &n.value,
            &n.selection,
            &n.text,
        ];
        let all = names
            .into_iter()
            .chain(&t.notices.names)
            .chain(&t.roles.text);
        let alone = [&t.notices.caret, &t.roles.password];
        assert!(all.chain(alone).all(|n| n.starts_with("AX")));
        assert!(!t.notices.names.is_empty() && !t.roles.text.is_empty());
        assert!(!t.codes.late.iter().any(|c| t.codes.none.contains(c)));
        assert!(t.codes.late.iter().chain(&t.codes.none).all(|&c| c < 0));
    }

    #[test]
    fn a_terminal_is_closed_whatever_the_case_of_its_id_and_a_text_editor_is_not() {
        assert!(table().closed("com.apple.terminal"));
        assert!(!table().closed("com.apple.TextEdit"));
        assert!(!table().closed(""));
    }

    #[test]
    fn every_app_hears_the_first_wake_and_the_named_browsers_the_second() {
        let wakes = |app| table().wakes(app).collect::<Vec<_>>();
        assert_eq!(wakes("com.apple.TextEdit"), ["AXManualAccessibility"]);
        assert_eq!(
            wakes("com.google.Chrome"),
            ["AXManualAccessibility", "AXEnhancedUserInterface"]
        );
    }
}
