//! The Models page on the find row (P13.5 design §5): its first opening takes the chip of the language's choice at the
//! page that holds it, the folder's buttons show under This PC, and a ticked row's buttons follow its kind under any
//! chip.

use kx_module_api::ports::{
    CloudRow, ModelChip, PanelButton, ServiceMark, VoiceClick, VoicePanel, VoiceTab,
};

use super::cloud::put;
use super::{chosen, models};
use crate::models::table;
use crate::panel::rig::{ALL_ROWS, Rig, row};
use crate::services::tests::shipped::{entry, model, pick, service};

/// English in front with the folder chosen, cloud on with services `on` switched on and keyed, at Home.
fn cloud_on(on: &[&str]) -> Rig {
    let mut rig = Rig::foldered();
    rig.scan(Vec::new());
    rig.settings.cloud = true;
    let entries: Vec<String> = on.iter().map(|id| entry(service(id), "")).collect();
    put(&mut rig, "services", &entries.join("\n"));
    rig.keyed.extend(on.iter().map(|id| (*id).to_owned()));
    rig
}

/// English picks `value`.
fn picks(rig: &mut Rig, value: &str) {
    put(rig, "picks", &format!(r#"en = "{value}""#));
}

/// The Models page opened from Home, as drawn.
fn opened(rig: &mut Rig) -> VoicePanel {
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    rig.view().unwrap()
}

/// The place of the shown row named `name`, a cloud model's or a local one's.
fn at(view: &VoicePanel, name: &str, cloud: bool) -> u8 {
    let rows = &models(view).rows;
    let at = rows
        .iter()
        .position(|r| r.name.expose() == name && r.cloud.is_some() == cloud);
    u8::try_from(at.unwrap()).unwrap()
}

/// Ticks the shown row named `name`, then gives the buttons that act.
fn tick(rig: &mut Rig, name: &str, cloud: bool) -> Vec<PanelButton> {
    let view = rig.view().unwrap();
    rig.click(&VoiceClick::Row(at(&view, name, cloud)));
    rig.view().unwrap().acts
}

#[test]
fn a_local_choice_opens_on_this_pc_at_the_page_holding_the_model_used() {
    let order = table().unwrap().order("en");
    let last = order.rows.last().unwrap();
    let mut rig = cloud_on(&["groq"]);
    picks(&mut rig, &last.id);
    let view = opened(&mut rig);
    assert_eq!(chosen(&view), ModelChip::Local);
    assert_eq!(view.pages.at + 1, view.pages.count, "the used model's page");
    let used = models(&view).rows.iter().find(|r| r.used);
    assert_eq!(
        used.map(|r| r.name.expose().as_str()),
        Some(last.name.as_str())
    );
    rig.click(&VoiceClick::Page { back: true });
    assert_eq!(
        rig.view().unwrap().pages.at + 2,
        view.pages.count,
        "a turn lets go"
    );
}

#[test]
fn a_cloud_choice_opens_on_its_services_chip_at_the_page_holding_it() {
    let router = service("openrouter");
    let mut rig = cloud_on(&["groq", "openrouter"]);
    let last = router.models.iter().rposition(|m| m.code("en").is_some());
    picks(&mut rig, &pick(router, last.unwrap()));
    let view = opened(&mut rig);
    assert_eq!(chosen(&view), ModelChip::Service(router.shown()));
    assert!(view.pages.count > 1, "the pick sits past the first page");
    assert_eq!(view.pages.at + 1, view.pages.count, "the pick's page");
    let rows = &models(&view).rows;
    let mine = |c: &CloudRow| c.service == router.shown();
    let only = rows.iter().all(|r| r.cloud.as_ref().is_some_and(mine));
    assert!(only, "its service's models alone");
    assert!(rows.iter().any(|r| r.used), "the pick shows");
}

#[test]
fn a_pick_waiting_for_a_service_off_opens_on_all_at_its_row_marked_off() {
    let groq = service("groq");
    let mut rig = cloud_on(&["groq"]);
    picks(&mut rig, &pick(groq, 0));
    rig.settings.services.clear();
    let view = opened(&mut rig);
    assert_eq!(models(&view).find.chips, [ModelChip::All, ModelChip::Local]);
    assert_eq!(chosen(&view), ModelChip::All, "an Off service has no chip");
    assert_eq!(
        view.pages.at + 1,
        view.pages.count,
        "the pick's page, after the local rows"
    );
    let rows = &models(&view).rows;
    let held = rows
        .iter()
        .find(|r| r.name.expose() == &model(groq, 0).name && r.cloud.is_some());
    let mark = held.and_then(|r| r.cloud.as_ref()).map(|c| c.mark);
    assert_eq!(mark, Some(ServiceMark::Off), "marked as today");
}

#[test]
fn the_folders_buttons_show_under_this_pc_and_a_ticked_rows_follow_its_kind_under_any_chip() {
    let small = &row("whisper-small-q5km").name;
    let groq = &model(service("groq"), 0).name;
    let mut rig = cloud_on(&["groq"]);
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    opened(&mut rig);
    let (back, close) = (PanelButton::Back, PanelButton::Close);
    let (change, open) = (PanelButton::Change, PanelButton::Open);
    assert_eq!(rig.view().unwrap().acts, [back, close, change, open]);
    let download = PanelButton::Download;
    assert_eq!(
        tick(&mut rig, small, false),
        [back, close, change, open, download]
    );
    rig.click(&VoiceClick::Chip(0));
    assert_eq!(
        rig.view().unwrap().acts,
        [back, close],
        "All: no folder line"
    );
    assert_eq!(
        tick(&mut rig, small, false),
        [back, close, download],
        "a local row's"
    );
    assert_eq!(
        tick(&mut rig, groq, true),
        [back, close, PanelButton::Use],
        "a cloud row's"
    );
    rig.click(&VoiceClick::Chip(2));
    assert_eq!(
        tick(&mut rig, groq, true),
        [back, close, PanelButton::Use],
        "Groq's"
    );
}

#[test]
fn a_first_download_under_all_asks_for_the_folder_on_this_pc_and_leaving_it_drops_the_question() {
    let small = &row("whisper-small-q5km").name;
    let mut rig = Rig::new();
    opened(&mut rig);
    rig.click(&VoiceClick::Chip(0));
    tick(&mut rig, small, false);
    rig.click(&VoiceClick::Button(PanelButton::Download));
    let view = rig.view().unwrap();
    assert_eq!(chosen(&view), ModelChip::Local, "where the question shows");
    assert!(models(&view).offer.is_some());
    rig.click(&VoiceClick::Chip(0));
    let acts = tick(&mut rig, small, false);
    assert!(acts.contains(&PanelButton::Download), "Download is back");
    rig.click(&VoiceClick::Chip(1));
    assert!(
        models(&rig.view().unwrap()).offer.is_none(),
        "the question went"
    );
}

#[test]
fn only_the_first_opening_takes_the_choices_chip_and_a_later_one_keeps_the_users() {
    let groq = service("groq");
    let mut rig = cloud_on(&["groq"]);
    picks(&mut rig, &pick(groq, 0));
    let view = opened(&mut rig);
    assert_eq!(chosen(&view), ModelChip::Service(groq.shown()), "the first");
    rig.click(&VoiceClick::Chip(1));
    rig.with(|p, f| p.find_write("wh", f));
    rig.click(&VoiceClick::Button(PanelButton::Back));
    let view = opened(&mut rig);
    let text = models(&view).find.text.expose().clone();
    assert_eq!((chosen(&view), text.as_str()), (ModelChip::Local, "wh"));
    assert!(rig.panel.hold.is_none(), "no row held");
}
