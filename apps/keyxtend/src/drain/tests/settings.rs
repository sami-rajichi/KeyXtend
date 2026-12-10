//! Settings' writes on the kernel's thread: a write reaches the kernel and the hub hears of it, a refused one and an
//! unknown switch change nothing, and Quit writes what still waits before the modules stop.

use super::clerk::{drained, with_clerk};
use super::*;
use crate::hidden::fixture::{self, Bed};
use kx_kernel::KERNEL;
use kx_module_api::page::Section;
use kx_ui::i18n::spelled;
use kx_ui::settings_acts::{ADVANCED, PICK, SECTION};
use serde_json::Value as Json;
use std::sync::mpsc::Receiver;
use toml::Value;

/// The kernel's log level, a choice on the system section's Advanced page.
const LEVEL: &str = "log_level";
/// The section that holds it.
const SYSTEM: Section = Section::System;
/// The kernel's list of switched-off modules.
const DISABLED: &str = "disabled";

/// A running kernel over `bed` whose clerk gave the desk to a new hub, and the hub's queue.
fn clerked(bed: &Bed) -> (Kernel, Arc<Hub>, Receiver<Request>) {
    let (hub, queue) = fixture::hub();
    let mut kernel = with_clerk(bed, &hub);
    kernel.boot().unwrap();
    (kernel, hub, queue)
}

/// The log level row, after opening Settings on the system section's Advanced page.
fn level_row(hub: &Arc<Hub>) -> Json {
    hub.settings_open();
    assert!(hub.settings_act(SECTION, "", &spelled(SYSTEM), 0));
    assert!(hub.settings_act(ADVANCED, "", "", 0));
    let view: Json = serde_json::from_str(&hub.settings_view()).unwrap();
    let rows = view["rows"].as_array().unwrap();
    rows.iter().find(|r| r["key"] == LEVEL).unwrap().clone()
}

/// The level the row shows picked.
fn picked(row: &Json) -> String {
    let choices = row["choices"].as_array().unwrap();
    let on = choices.iter().find(|c| c["on"] == true).unwrap();
    on["id"].as_str().unwrap().to_owned()
}

/// Picks `level` on the row, as a click does.
fn pick(hub: &Arc<Hub>, level: &str) {
    let row = level_row(hub);
    let choices = row["choices"].as_array().unwrap();
    let at = choices.iter().position(|c| c["id"] == level).unwrap();
    let at = i32::try_from(at).unwrap();
    assert!(hub.settings_act(PICK, KERNEL.as_str(), LEVEL, at));
}

/// The kernel's `key` as the settings file holds it.
fn saved(bed: &Bed, key: &str) -> Option<Value> {
    let file = kx_settings::peek(&bed.files())?;
    file.get(KERNEL.as_str())?.get(key).cloned()
}

/// A write of the log level.
fn level(l: &str) -> Request {
    let values = Table::from_iter([(LEVEL.to_owned(), Value::from(l))]);
    Request::SetValues {
        owner: KERNEL,
        values,
    }
}

#[test]
fn a_write_reaches_the_kernel_the_hub_hears_of_it_and_a_refused_one_changes_nothing() {
    let bed = Bed::new();
    let (kernel, hub, queue) = clerked(&bed);
    pick(&hub, "debug");
    hub.settings_close();
    let module = ModuleId::new("nobody");
    let more = vec![
        level("trace"),
        level("loud"),
        Request::SetEnabled { module, on: false },
    ];
    drained(kernel, &hub, &queue, more);
    let trace = Some(Value::from("trace"));
    assert_eq!(
        saved(&bed, LEVEL),
        trace,
        "the refused level changed nothing"
    );
    assert_eq!(
        picked(&level_row(&hub)),
        "trace",
        "the hub heard its write was drained"
    );
    let off = saved(&bed, DISABLED);
    let none = off
        .as_ref()
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty);
    assert!(none, "the unknown switch switched nothing off: {off:?}");
}

#[test]
fn quit_writes_the_settings_that_wait_before_the_modules_stop() {
    let bed = Bed::new();
    let (kernel, hub, queue) = clerked(&bed);
    pick(&hub, "debug");
    assert!(hub.quit());
    drain(kernel, &hub, &queue, None, None);
    assert_eq!(saved(&bed, LEVEL), Some(Value::from("debug")));
}
