//! A row kept in the table but not offered (ADR-0050): no shipped row is hidden since 2026-12-10, so a made-up one
//! stands for a row hidden until the owner tests it, and the tests of that rule read the table that holds it.

use std::sync::LazyLock;

use super::{Services, with_rows};

/// The made-up rows not offered.
pub(crate) const NOT_OFFERED: [&str; 1] = ["hidden-test"];

/// A made-up form row not offered, as a row hidden until the owner tests it is written.
pub(crate) const HIDDEN: &str = r#"
[[services]]
id = "hidden-test"
name = "Hidden Test"
shape = "form"
form = { lang = "language", list = false }
host = "stt.example.com"
address = "https://stt.example.com/v1/audio/transcriptions"
test = "https://stt.example.com/v1/models"
header = "bearer"
keys = "https://stt.example.com/keys"
limits = { cap_mb = 25, max_mb = 23, max_s = 600, per_min = 60, at_once = 4 }
other = true
terms = 1
offered = false
untested = true

[[services.models]]
id = "vendor/model-large-v3"
name = "Model Large v3"
langs = "whisper"

[services.facts]
read = 2026-11-17
source = "https://stt.example.com/data"
currency = "USD"
place = { id = "us" }
trains = { id = "never" }
keeps = { id = "none" }
free = { id = "unknown" }
light = { id = "unknown" }
heavy = { id = "unknown" }
"#;

/// The shipped table with the made-up hidden row after it.
static TABLE: LazyLock<Services> = LazyLock::new(|| with_rows(HIDDEN));

/// The shipped table with the made-up hidden row, held for the run.
pub(crate) fn with_hidden() -> &'static Services {
    &TABLE
}
