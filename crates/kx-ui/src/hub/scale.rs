//! A new system scale that running programs are not told of, as on KDE (P14): one notice says it comes at the next start.
//! Its Quit quits as the tray's does, and the user starts the app again, as it never starts itself.

use super::Hub;
use kx_module_api::{Notice, NoticeAsk, keys};
use std::sync::Arc;

impl Hub {
    /// Hears each new scale our windows cannot follow; the guard holds the hub weakly.
    pub(super) fn hear_scale(self: &Arc<Self>) {
        let hub = Arc::downgrade(self);
        self.ports.guard.on_scale(Arc::new(move || {
            if let Some(hub) = hub.upgrade() {
                hub.notice(Notice {
                    ask: Some(&NoticeAsk::QUIT_LATER),
                    ..Notice::plain(keys::SCALE_WAITS)
                });
            }
        }));
    }
}

/// True when a yes to `notice` asks the app to quit.
pub(super) fn quits(notice: &Notice) -> bool {
    notice.key == keys::SCALE_WAITS
}
