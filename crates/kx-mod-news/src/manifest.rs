//! What the news module declares (ADR-0111): one look at a fixed address, and the browser for the download page.

use kx_module_api::ports::{CalendarKey, NewsKey, WebLinkKey};
use kx_module_api::{Capability, Manifest, ModuleId, ServiceKey};

use crate::settings::SPEC;

/// The module's id, which also names its settings section.
pub const ID: ModuleId = ModuleId::new("news");

/// The module's manifest: `Network` gates the look and `OpenLink` the browser link.
pub static MANIFEST: Manifest = Manifest {
    id: ID,
    version: env!("CARGO_PKG_VERSION"),
    requires: &[NewsKey::ID, WebLinkKey::ID, CalendarKey::ID],
    provides: &[],
    capabilities: &[Capability::Network, Capability::OpenLink],
    settings: Some(&SPEC),
    essential: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::{LookNow, Looking};
    use kx_module_api::{Event, Notice, NoticeAnswered};

    #[test]
    fn it_needs_the_look_the_link_and_the_calendar_and_provides_nothing() {
        let want = [NewsKey::ID, WebLinkKey::ID, CalendarKey::ID];
        assert_eq!(MANIFEST.requires, want);
        assert_eq!(MANIFEST.provides, []);
    }

    #[test]
    fn it_holds_the_two_gates_its_services_need_and_no_other() {
        let want = [Capability::Network, Capability::OpenLink];
        assert_eq!(MANIFEST.capabilities, want);
        let gates = [NewsKey::CAPABILITY, WebLinkKey::CAPABILITY];
        assert_eq!(gates, want.map(Some));
        assert_eq!(CalendarKey::CAPABILITY, None);
    }

    #[test]
    fn the_events_it_hears_and_sends_need_no_capability() {
        let gates = [
            Notice::CAPABILITY,
            NoticeAnswered::CAPABILITY,
            LookNow::CAPABILITY,
            Looking::CAPABILITY,
        ];
        assert_eq!(gates, [None; 4]);
    }

    #[test]
    fn it_owns_the_news_section_and_can_be_switched_off() {
        assert_eq!(MANIFEST.id.as_str(), "news");
        assert!(MANIFEST.settings.is_some_and(|s| s.version == 1));
        assert!(!MANIFEST.essential);
    }
}
