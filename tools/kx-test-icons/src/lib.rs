//! Test tool: the Qt Quick tests' QML plugin with the icon provider and the soft shadows' adopter, built from
//! `plugin.h` by the build script; kx-ui's texts test lays the library out beside the icons, where `qmltest/qmldir`
//! loads it. Its only Rust is the entry point Qt looks up off Windows.
#![deny(unsafe_code)]

/// Qt's plugin entry point off Windows, where a Rust library exports only Rust's symbols; it hands on moc's, which the
/// build script renames (`ENTRY`).
#[cfg(not(windows))]
#[allow(
    unsafe_code,
    reason = "Qt finds a plugin by an unmangled C name, which hands on moc's C function"
)]
mod entry {
    use std::ffi::c_void;

    unsafe extern "C" {
        /// moc's `qt_plugin_instance`, under the build script's name.
        fn kx_qt_plugin_instance() -> *mut c_void;
    }

    /// The plugin's one object, which moc makes at the first call and keeps.
    #[unsafe(no_mangle)]
    pub extern "C" fn qt_plugin_instance() -> *mut c_void {
        // SAFETY: moc's function takes nothing, and makes and owns the object it returns.
        unsafe { kx_qt_plugin_instance() }
    }
}
