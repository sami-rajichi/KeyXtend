//! The Models page opened from Home shows the pick's chip, on the pick's page, while the language in front has a cloud
//! pick, All while that pick waits for its service Off, else This PC; Download and Back from the folders open This
//! PC.

use kx_module_api::ports::{PanelButton, Unavailable, VoiceClick, VoiceTab};

use super::super::super::rig::{ALL, Rig, THIS_PC};
use super::super::models;
use super::{apply, home, put};
use crate::services::tests::shipped::{entry, first, pick};
use crate::services::tests::{ROUTER, with_rows};
use crate::services::{self, Service};

/// The first service's chip, after All and This PC.
const FIRST_CHIP: u8 = 2;

/// Cloud on, with the first offered row on and keyed, at Home.
fn groq_on() -> Rig {
    let mut rig = Rig::new();
    rig.settings.cloud = true;
    put(&mut rig, "services", &entry(first(), ""));
    rig.keyed.insert(first().id.clone());
    rig
}

/// As `groq_on`, with that row's first model picked for English.
fn picked() -> Rig {
    let mut rig = groq_on();
    let picks = format!(r#"en = "{}""#, pick(first(), 0));
    put(&mut rig, "picks", &picks);
    rig
}

/// The place of the Models page's chosen chip, as shown.
fn chip(rig: &mut Rig) -> u8 {
    models(&rig.view().unwrap()).find.chip
}

/// Models opened first after the panel opens, from Home: its chosen chip's place, and whether its first row is in use.
fn opened(rig: &mut Rig) -> (u8, bool) {
    rig.panel.close();
    rig.panel.open();
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let view = rig.view().unwrap();
    let sheet = models(&view);
    (sheet.find.chip, sheet.rows.first().is_some_and(|r| r.used))
}

#[test]
fn models_from_home_opens_on_the_picks_chip_while_the_language_has_a_cloud_pick() {
    assert_eq!(opened(&mut groq_on()).0, THIS_PC, "no pick");
    let mut rig = picked();
    let used = (FIRST_CHIP, true);
    assert_eq!(opened(&mut rig), used, "the pick in use");
    rig.settings.services.clear();
    assert_eq!(opened(&mut rig).0, ALL, "waiting, Off");
    rig.settings.cloud = false;
    assert_eq!(opened(&mut rig).0, THIS_PC, "cloud off");
    let mut hidden = picked();
    hidden.hidden = true;
    assert_eq!(opened(&mut hidden).0, THIS_PC, "a hidden run");
}

#[test]
fn after_use_on_a_cloud_model_models_opens_on_its_chip_again() {
    let mut rig = groq_on();
    assert_eq!(opened(&mut rig).0, THIS_PC);
    rig.click(&VoiceClick::Chip(FIRST_CHIP));
    rig.click(&VoiceClick::Row(0));
    let out = rig.click(&VoiceClick::Button(PanelButton::Use));
    apply(&mut rig, &out);
    rig.panel.close();
    rig.panel.open();
    assert_eq!(opened(&mut rig), (FIRST_CHIP, true));
}

#[test]
fn a_pick_the_keep_nothing_switch_rules_out_opens_on_its_chip_with_its_reason() {
    let mut rig = Rig::new();
    rig.services = Some(with_rows(ROUTER));
    rig.settings.cloud = true;
    let router = r#""router-test" = { on = 2026-11-01, terms = 1, keep = true }"#;
    put(&mut rig, "services", router);
    put(&mut rig, "picks", r#"en = "router-test:kept/model""#);
    rig.keyed.insert("router-test".into());
    assert_eq!(opened(&mut rig).0, FIRST_CHIP, "the one service on");
    let view = rig.view().unwrap();
    let rows = &models(&view).rows;
    let kept = rows.iter().find(|r| r.name.expose() == "Kept");
    let cloud = kept.and_then(|r| r.cloud.as_ref());
    let why = cloud.and_then(|c| c.unavailable);
    assert_eq!(why, Some(Unavailable::KeepNothing));
}

#[test]
fn the_cloud_pick_opens_on_the_page_that_holds_it_under_its_services_chip_till_a_page_turns() {
    let en = |r: &Service| r.models.iter().filter(|m| m.code("en").is_some()).count();
    let table = services::table().unwrap();
    let rows: Vec<&Service> = table.offered().filter(|r| en(r) > 0).collect();
    let mut rig = Rig::new();
    rig.settings.cloud = true;
    let on: Vec<String> = rows.iter().map(|r| entry(r, "")).collect();
    put(&mut rig, "services", &on.join("\n"));
    rig.keyed.extend(rows.iter().map(|r| r.id.clone()));
    // The service with the most English models, whose last one sits past its first page.
    let most = rows.iter().max_by_key(|r| en(r)).unwrap();
    let n = most.models.iter().rposition(|m| m.code("en").is_some());
    let picks = format!(r#"en = "{}""#, pick(most, n.unwrap()));
    put(&mut rig, "picks", &picks);
    home(&mut rig);
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let view = rig.view().unwrap();
    assert!(view.pages.count > 1, "the pick sits past the first page");
    assert_eq!(view.pages.at + 1, view.pages.count, "the pick's page");
    assert!(models(&view).rows.iter().any(|r| r.used), "the pick shows");
    rig.click(&VoiceClick::Page { back: true });
    let back = rig.view().unwrap().pages.at;
    assert_eq!(back + 2, view.pages.count, "a page turn lets go");
}

#[test]
fn download_and_back_from_the_folders_open_this_pc_with_a_cloud_pick() {
    let mut rig = picked();
    assert_eq!(opened(&mut rig).0, FIRST_CHIP, "the pick's chip, kept");
    home(&mut rig);
    rig.with(|p, f| p.download_for("en", f));
    assert_eq!(chip(&mut rig), THIS_PC, "the bar's Download");
    rig.click(&VoiceClick::Button(PanelButton::Change));
    rig.click(&VoiceClick::Button(PanelButton::Back));
    assert_eq!(chip(&mut rig), THIS_PC, "Back from the folders");
}
