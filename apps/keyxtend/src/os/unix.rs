//! What Linux and macOS start alike: the one running copy in the user's runtime folder.

use kx_platform::ui::Instance;
use kx_platform::{APP_DIR_NAME, absent};
use kx_platform_unix::instance::UnixInstance;
use std::sync::Arc;

/// The lock and socket in the runtime folder; without one, a plain line on standard error, as the log is not open yet,
/// and the copy runs unchecked.
pub fn instance() -> Arc<dyn Instance> {
    match UnixInstance::new(APP_DIR_NAME) {
        Ok(instance) => Arc::new(instance),
        Err(e) => {
            eprintln!("KeyXtend: {e}");
            Arc::new(absent::NoInstance)
        }
    }
}
