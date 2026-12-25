//! The root manifest's stage settings, which the helper's tests hold it to.
#![allow(dead_code, reason = "Each test file uses a part.")]

use toml::Value;

/// The root manifest, from this crate.
const ROOT_MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");

/// The root manifest's `[workspace.metadata.stage]`.
#[must_use]
pub fn stage() -> Value {
    let root: Value = toml::from_str(&std::fs::read_to_string(ROOT_MANIFEST).unwrap()).unwrap();
    root["workspace"]["metadata"]["stage"].clone()
}

/// The texts in the list under `key` of `value`, lower case.
#[must_use]
pub fn names(value: &Value, key: &str) -> Vec<String> {
    let list = value[key].as_array().unwrap().iter();
    list.map(|v| v.as_str().unwrap().to_lowercase()).collect()
}
