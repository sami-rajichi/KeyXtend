//! The page's buttons that open something else: Voice and Snip open their panels as the tray's rows
//! do, Backup page asks the vault module to open Quick-fill on its backup pages, so no secret is typed into Settings
//! (ADR-0040), Open my settings folder shows the folder, and Quit takes the tray's one quit path. Reset size writes as
//! any change does.

use super::pages;
use crate::hub::Hub;
use kx_module_api::page::{Action, Control};

impl Hub {
    /// Opens what the button row `key` of `owner` names: `Some(true)` when it opened, `Some(false)` when it could not
    /// now, and `None` for a row that writes instead or that is not there.
    pub(super) fn settings_press(&self, owner: &str, key: &str) -> Option<bool> {
        let action = {
            let desk = self.window().desk.clone()?;
            let owners = desk.sections();
            let Control::Button(action) = pages::find(&owners, owner, key)?.row.control else {
                return None;
            };
            action
        };
        match action {
            Action::VoicePanel => self.voice_open(),
            Action::SnipPanel => self.snip_open(),
            Action::Backup => return Some(self.fill_backup()),
            Action::SettingsFolder => return Some(self.settings_folder_show()),
            Action::Quit => return Some(self.quit()),
            Action::ResetSize => return None,
        }
        Some(true)
    }
}
