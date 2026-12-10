//! The folder reveal's grant: only voice typing (ADR-0046), Snip, for Open folder and Play (ADR-0056), and the ui, for
//! Settings' Open my settings folder (P13), may hold `OpenFolder` or ask for the reveal, which reaches only its holders.

use super::{asking, holders, reached};
use crate::rig::Rig;
use kx_module_api::ports::{FolderReveal, FolderRevealKey};
use kx_module_api::{Capability, ModuleId, ServiceKey};
use kx_platform_fake::FakeFolderReveal;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The three modules the gate is for; the player behind it reaches them too.
pub(super) const OPENERS: [ModuleId; 3] = [kx_mod_voice::ID, kx_mod_snip::ID, kx_ui::ID];

#[test]
fn only_voice_typing_snip_and_the_ui_hold_open_folder_and_ask_for_the_reveal() {
    let openers = BTreeSet::from(OPENERS);
    assert_eq!(
        holders(Capability::OpenFolder),
        openers,
        "ADR-0046, ADR-0056, P13"
    );
    assert_eq!(asking(&[FolderRevealKey::ID]), openers);
}

#[test]
fn the_folder_reveal_reaches_only_the_open_folder_holders() {
    let reveal: Arc<dyn FolderReveal> = Arc::new(FakeFolderReveal::new());
    let got = reached::<FolderRevealKey>(&Rig::new(), &reveal);
    assert_eq!(got, holders(Capability::OpenFolder));
}
