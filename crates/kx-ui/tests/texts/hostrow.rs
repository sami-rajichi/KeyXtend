//! Each system's own texts and system key icon (ADR-0065, ADR-0078), which the Qt Quick fit test lays on the board so
//! every system's bottom row is checked in each language.

use crate::hosts::hosted;
use crate::qml::{HEAD, LANGS, fixture, var};
use kx_module_api::{HostOs, SYSTEM_KEY};
use kx_ui::I18n;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// The fixture the Qt Quick tests read.
pub const FILE: &str = "hosts.js";

/// Language `tag`'s per-host texts on each system, by the plain key the code names.
fn lang(tag: &str) -> Value {
    let bases: BTreeSet<String> = hosted(tag).into_iter().map(|(_, b)| b).collect();
    let on = |os: HostOs| {
        let t = I18n::new(kx_ui::find(tag).expect("a shipped language"), os);
        let own = bases.iter().filter(|k| t.has(k));
        let texts: Map<String, Value> =
            own.map(|k| (k.clone(), Value::String(t.text(k)))).collect();
        (os.name().to_owned(), Value::Object(texts))
    };
    Value::Object(HostOs::ALL.into_iter().map(on).collect())
}

/// Each system's system key icon, as its board names it.
fn icons() -> Value {
    let icon = |os: HostOs| (os.name().to_owned(), Value::String(os.key_icon(SYSTEM_KEY)));
    Value::Object(HostOs::ALL.into_iter().map(icon).collect())
}

#[test]
fn the_qml_host_fixture_holds_each_systems_texts_and_system_key() {
    let texts = LANGS.iter().map(|tag| ((*tag).to_owned(), lang(tag)));
    let text = format!(
        "{HEAD}{}{}{}",
        var("system", &Value::from(SYSTEM_KEY), false),
        var("icons", &icons(), true),
        var("texts", &Value::Object(texts.collect()), true)
    );
    fixture(FILE.into(), &text);
}
