//! The page's buttons that open something else: Voice and Snip open their panels as the tray's rows do, Backup page
//! asks the vault module to open Quick-fill on its backup pages, so no secret is typed into Settings (ADR-0040), Open my
//! settings folder and Parts by others show a folder, About's other keys open a web page, Quit takes the tray's one quit
//! path, and Look now asks the module that owns the row, which answers on the banner. A button whose feature does not
//! run does nothing but say so on its row. Reset size writes as any change does.

use super::{features, pages};
use crate::hub::Hub;
use kx_module_api::ModuleId;
use kx_module_api::page::{Action, Control};
use kx_module_api::ports::LookNow;
use std::sync::Arc;

impl Hub {
    /// Opens what the button row `key` of `owner` names: `Some(true)` when it opened, `Some(false)` when it could not
    /// now, and `None` for a row that writes instead or that is not there.
    pub(super) fn settings_press(self: &Arc<Self>, owner: &str, key: &str) -> Option<bool> {
        let desk = self.window().desk.clone()?;
        let (action, owner) = {
            let owners = desk.sections();
            let placed = pages::find(&owners, owner, key)?;
            let Control::Button(action) = placed.row.control else {
                return None;
            };
            if features::idle(&*desk, placed).is_some() {
                // The page may be older than the feature's stop, so its row says why from now on.
                self.settings_woken();
                return Some(false);
            }
            (action, placed.owner.owner)
        };
        match action {
            Action::VoicePanel => self.voice_open(),
            Action::SnipPanel => self.snip_open(),
            Action::Backup => return Some(self.fill_backup()),
            Action::SettingsFolder => return Some(self.settings_folder_show()),
            Action::Quit => return Some(self.quit()),
            Action::MakerPage | Action::Website | Action::ProblemPage => {
                return Some(self.settings_page_open(action));
            }
            Action::Licences => return Some(self.settings_licences_show()),
            Action::LookNow => self.look_now(owner),
            Action::ResetSize => return None,
        }
        Some(true)
    }

    /// Asks `owner`, the module of the Look now row, to look for a new version, after every change that waits is
    /// written: a write starts the module again, so while one of its own is out the ask waits for the app to drain it.
    fn look_now(&self, owner: ModuleId) {
        self.settings_flush(true);
        let waits = {
            let mut s = self.window();
            let out = s.pending.out(owner);
            if out {
                s.look = Some(owner);
            }
            out
        };
        if !waits {
            self.look_asked();
        }
    }

    /// The app drained a write of `owner`: a Look now that waited for it is asked, once no other write of it is out.
    pub(super) fn look_after(&self, owner: ModuleId) {
        let asks = {
            let mut s = self.window();
            let due = s.look == Some(owner) && !s.pending.out(owner);
            due && s.look.take().is_some()
        };
        if asks {
            self.look_asked();
        }
    }

    /// Sends the ask for a look.
    fn look_asked(&self) {
        self.send_gated(&LookNow, "a look for a new version was not asked");
    }

    /// The news module says whether a look the user asked for runs, which Look now's row tells.
    pub(in crate::hub) fn settings_looking(&self, on: bool) {
        let was = std::mem::replace(&mut self.window().looking, on);
        if was != on {
            self.settings_reword();
        }
    }
}
