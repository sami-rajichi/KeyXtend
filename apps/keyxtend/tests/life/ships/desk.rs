//! The Settings desk's gate (ADR-0063): only the ui declares `EditSettings`, so the kernel's desk reaches the ui alone.
//! Only the ui, the keyboard and the layouts are essential, so Settings never offers their switch.

use super::holders;
use crate::rig::Rig;
use keyxtend::boot::modules;
use keyxtend::hidden::Run;
use kx_module_api::{Capability, ModuleId};
use std::collections::BTreeSet;

#[test]
fn only_the_ui_holds_edit_settings() {
    let want = BTreeSet::from([kx_ui::ID]);
    assert_eq!(holders(Capability::EditSettings), want, "ADR-0063");
}

#[test]
fn only_the_ui_the_keyboard_and_the_layouts_are_essential() {
    let shipped = modules(&Rig::new().load().hub, &Run::Normal);
    let manifests = shipped.iter().map(|m| m.manifest());
    let essential: BTreeSet<ModuleId> = manifests.filter(|m| m.essential).map(|m| m.id).collect();
    let want = BTreeSet::from([kx_ui::ID, kx_mod_keyboard::ID, kx_mod_layouts::ID]);
    assert_eq!(essential, want, "the app cannot run without them");
}
