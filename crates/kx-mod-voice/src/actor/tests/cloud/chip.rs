//! The Models page's chip through the actor: after Use on a cloud model, the panel opened again shows Models on that
//! service's chip, where the language's pick is.

use kx_module_api::ports::{PanelButton, VoiceSheet, VoiceTab};

use super::*;
use crate::actor::Msg;
use crate::panel::rig::THIS_PC;

/// Groq's chip: after All and This PC, the one service on.
const GROQ_CHIP: u8 = 2;

/// The place of the Models page's chosen chip as last drawn; `None` on another page.
fn chip(rig: &Rig) -> Option<u8> {
    match rig.views().last()?.panel.clone()?.sheet {
        VoiceSheet::Models(sheet) => Some(sheet.find.chip),
        _ => None,
    }
}

/// Opens the panel on Models, from Home.
fn open_models(rig: &mut Rig) {
    rig.send(Msg::Open);
    rig.act(VoiceClick::Open(VoiceTab::Models));
}

#[test]
fn after_use_on_a_cloud_model_models_opens_on_its_services_chip_again() {
    let mut rig = Rig::build(|fake, host| {
        groq(fake, host);
        host.put("picks", table(""));
    });
    open_models(&mut rig);
    assert_eq!(chip(&rig), Some(THIS_PC), "no cloud pick yet");
    rig.act(VoiceClick::Chip(GROQ_CHIP));
    rig.act(VoiceClick::Row(0));
    rig.act(VoiceClick::Button(PanelButton::Use));
    rig.send(Msg::Close);
    open_models(&mut rig);
    assert_eq!(chip(&rig), Some(GROQ_CHIP));
}
