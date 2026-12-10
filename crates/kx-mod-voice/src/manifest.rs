//! What the voice module declares (ADR-0042, ADR-0058): the microphone through the speech port, downloads the user
//! asks for, its sealed store on its own shelf, the focused box, Copy, the calendar's dates and its models folder
//! shown (ADR-0046), the cloud port, a card's link and the key page's Paste (ADR-0047); it never types.

use kx_module_api::ports::{
    CalendarKey, ClipboardWriterKey, CloudSpeechKey, FieldWatchKey, FolderRevealKey, ModelFilesKey,
    SessionWatchKey, SpeechKey, VoiceShelfKey, WebLinkKey,
};
use kx_module_api::{Capability, Manifest, ModuleId, ServiceKey};

use crate::settings::SPEC;

/// The module's id, which also names its settings section.
pub const ID: ModuleId = ModuleId::new("voice");

/// The module's manifest: `Voice` gates its events, and each port's gate comes with the port.
pub static MANIFEST: Manifest = Manifest {
    id: ID,
    version: env!("CARGO_PKG_VERSION"),
    requires: &[
        SpeechKey::ID,
        ModelFilesKey::ID,
        SessionWatchKey::ID,
        FieldWatchKey::ID,
        ClipboardWriterKey::ID,
        FolderRevealKey::ID,
        VoiceShelfKey::ID,
        CalendarKey::ID,
        WebLinkKey::ID,
        CloudSpeechKey::ID,
    ],
    provides: &[],
    capabilities: &[
        Capability::Voice,
        Capability::Speech,
        Capability::Network,
        Capability::SecretStore,
        Capability::ReadFocusedText,
        Capability::WriteClipboard,
        Capability::OpenFolder,
        Capability::OpenLink,
        Capability::ReadClipboard,
    ],
    settings: Some(&SPEC),
    essential: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::Event;
    use kx_module_api::ports::{
        ClipTake, ClipTaken, LayoutAsk, LayoutChanged, PasteText, PointerPressed, PressesAsk,
        PressesWanted, SealedShelfKey, TextAsk, TextDone, TextPasted, Typed, VoiceAct, VoiceAsk,
        VoiceClose, VoiceKey, VoiceLine, VoiceLineKey, VoiceLit, VoiceOpen, VoiceView,
    };

    #[test]
    fn it_holds_the_plans_capabilities_and_never_injects_input() {
        // Speech reaches the microphone through its own gate; `Microphone` is Snip's recorder pass (ADR-0058).
        let want = [
            Capability::Voice,
            Capability::Speech,
            Capability::Network,
            Capability::SecretStore,
            Capability::ReadFocusedText,
            Capability::WriteClipboard,
            Capability::OpenFolder,
            Capability::OpenLink,
            Capability::ReadClipboard,
        ];
        assert_eq!(MANIFEST.capabilities, want);
        assert!(!MANIFEST.capabilities.contains(&Capability::InjectInput));
        assert!(!MANIFEST.capabilities.contains(&Capability::Microphone));
    }

    #[test]
    fn it_shows_its_models_folder_through_the_folder_reveal_and_a_cards_link_through_the_web_link()
    {
        assert!(MANIFEST.requires.contains(&FolderRevealKey::ID));
        assert_eq!(FolderRevealKey::CAPABILITY, Some(Capability::OpenFolder));
        // The app provides the web link; without it the kernel never starts the module (`Reason::Missing`), and a host
        // that refuses the lookup leaves Link to log why.
        assert!(MANIFEST.requires.contains(&WebLinkKey::ID));
        assert_eq!(WebLinkKey::CAPABILITY, Some(Capability::OpenLink));
        assert!(MANIFEST.declares(Capability::OpenLink));
    }

    #[test]
    fn it_requires_the_cloud_port_the_app_provides_under_the_network_gate() {
        // Without the port the kernel never starts the module (`Reason::Missing`); a host that refuses the lookup
        // leaves each upload to end with the fault note.
        assert!(MANIFEST.requires.contains(&CloudSpeechKey::ID));
        assert_eq!(CloudSpeechKey::CAPABILITY, Some(Capability::Network));
        assert!(MANIFEST.declares(Capability::Network));
    }

    #[test]
    fn it_keeps_its_store_on_its_own_shelf_and_dates_by_the_calendar() {
        assert!(MANIFEST.requires.contains(&VoiceShelfKey::ID));
        assert!(!MANIFEST.requires.contains(&SealedShelfKey::ID));
        assert!(MANIFEST.requires.contains(&CalendarKey::ID));
    }

    #[test]
    fn the_events_it_hears_from_others_need_only_gates_it_holds() {
        let heard = [
            Typed::CAPABILITY,
            PointerPressed::CAPABILITY,
            PressesWanted::CAPABILITY,
            PressesAsk::CAPABILITY,
            LayoutChanged::CAPABILITY,
            LayoutAsk::CAPABILITY,
            TextPasted::CAPABILITY,
            ClipTaken::CAPABILITY,
        ];
        assert!(heard.into_iter().flatten().all(|c| MANIFEST.declares(c)));
    }

    // Paste at once asks the clipboard history to paste through the gate Copy holds; the key page's Paste reads the
    // clipboard's text through `ClipTake`, as Quick-fill's does, under `ReadClipboard`.
    #[test]
    fn paste_at_once_needs_the_write_gate_and_the_key_pages_paste_the_read_gate() {
        let write = Some(Capability::WriteClipboard);
        assert_eq!([PasteText::CAPABILITY, TextPasted::CAPABILITY], [write; 2]);
        let read = Some(Capability::ReadClipboard);
        assert_eq!([ClipTake::CAPABILITY, ClipTaken::CAPABILITY], [read; 2]);
        assert!(MANIFEST.declares(Capability::ReadClipboard));
    }

    #[test]
    fn every_service_it_needs_is_gated_by_a_capability_it_holds() {
        let gates = [
            SpeechKey::CAPABILITY,
            ModelFilesKey::CAPABILITY,
            SessionWatchKey::CAPABILITY,
            FieldWatchKey::CAPABILITY,
            ClipboardWriterKey::CAPABILITY,
            FolderRevealKey::CAPABILITY,
            VoiceShelfKey::CAPABILITY,
            CalendarKey::CAPABILITY,
            WebLinkKey::CAPABILITY,
            CloudSpeechKey::CAPABILITY,
        ];
        assert_eq!(MANIFEST.requires.len(), gates.len());
        assert!(
            gates
                .into_iter()
                .flatten()
                .all(|cap| MANIFEST.declares(cap))
        );
        assert!(MANIFEST.provides.is_empty());
    }

    #[test]
    fn the_events_it_uses_need_the_voice_gate() {
        let voice = Some(Capability::Voice);
        let events = [
            VoiceKey::CAPABILITY,
            VoiceLit::CAPABILITY,
            VoiceOpen::CAPABILITY,
            VoiceView::CAPABILITY,
            VoiceAct::CAPABILITY,
            VoiceAsk::CAPABILITY,
            TextAsk::CAPABILITY,
            TextDone::CAPABILITY,
            VoiceLineKey::CAPABILITY,
            VoiceLine::CAPABILITY,
            VoiceClose::CAPABILITY,
        ];
        assert_eq!(events, [voice; 11]);
    }

    #[test]
    fn it_owns_the_voice_section() {
        assert_eq!(MANIFEST.id.as_str(), "voice");
        assert!(MANIFEST.settings.is_some_and(|s| s.version == 1));
    }
}
