//! Each absent adapter gives its port's own unavailable or empty answer, whatever it is asked.

mod input;
mod snip;
mod store;
mod text;
mod ui;
mod voice;

use std::path::PathBuf;

/// A plain absolute folder on this system, which no absent adapter touches.
fn folder() -> PathBuf {
    std::env::temp_dir()
}

/// A callback that hears nothing worth keeping.
fn deaf<T>() -> Box<dyn Fn(T) + Send> {
    Box::new(|_| {})
}
