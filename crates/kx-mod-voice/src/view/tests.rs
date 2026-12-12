//! The panel's view: pages hold `page_rows` rows, 5 by default, and turn within the list; the home list names the
//! model, the device, the last Compare and the counts; Try again acts as the flow allows; History names a cloud text's
//! model and service, as the run's table names them.

use kx_module_api::ports::{
    DeviceLabel, DeviceName, Pages, PanelButton, ServiceName, VoiceClick, VoiceHome, VoiceSheet,
    VoiceTab,
};

use kx_module_api::{Redacted, Zeroizing};

use super::{service_of, shown_name};
use crate::cloud::pick_text;
use crate::counts::Board;
use crate::panel::rig::{ROWS, Rig, cpu};
use crate::services::tests::shipped::{first, model, pick};
use crate::services::tests::{ROUTER, with_rows};

mod models;

/// The rig on `tab`.
fn on(tab: VoiceTab) -> Rig {
    let mut rig = Rig::foldered();
    rig.click(&VoiceClick::Open(tab));
    rig
}

#[test]
fn a_page_holds_five_rows_and_turns_within_the_list() {
    let mut rig = on(VoiceTab::Models);
    let view = rig.view().unwrap();
    assert_eq!(
        view.pages,
        Pages { at: 0, count: 3 },
        "eleven English models"
    );
    let VoiceSheet::Models(sheet) = view.sheet else {
        panic!("not Models");
    };
    assert_eq!(sheet.rows.len(), usize::from(ROWS));
    for _ in 0..3 {
        rig.click(&VoiceClick::Page { back: false });
    }
    assert_eq!(
        rig.view().unwrap().pages,
        Pages { at: 2, count: 3 },
        "the last page holds"
    );
    rig.click(&VoiceClick::Page { back: true });
    assert_eq!(rig.view().unwrap().pages.at, 1);
}

#[test]
fn the_history_pages_by_five() {
    let mut rig = Rig::new();
    rig.texts(12);
    rig.click(&VoiceClick::Open(VoiceTab::History));
    assert_eq!(rig.view().unwrap().pages.count, 3);
    rig.click(&VoiceClick::Page { back: false });
    rig.click(&VoiceClick::Page { back: false });
    let VoiceSheet::History(sheet) = rig.view().unwrap().sheet else {
        panic!("not History");
    };
    assert_eq!(sheet.rows.len(), 2);
}

#[test]
fn a_row_on_another_page_ticks_what_that_page_shows() {
    let mut rig = on(VoiceTab::Models);
    rig.click(&VoiceClick::Page { back: false });
    rig.click(&VoiceClick::Row(0));
    let VoiceSheet::Models(sheet) = rig.view().unwrap().sheet else {
        panic!("not Models");
    };
    assert!(sheet.rows[0].tick);
}

#[test]
fn zero_rows_from_the_ui_count_as_one() {
    let mut rig = on(VoiceTab::Models);
    rig.click(&VoiceClick::Rows(0));
    assert_eq!(rig.view().unwrap().pages.count, 11);
}

#[test]
fn the_home_list_names_the_model_the_device_compare_and_the_counts() {
    let default = crate::models::table().unwrap().default_for("en").unwrap();
    let mut rig = Rig::foldered();
    rig.holds(&[default]);
    rig.texts(3);
    rig.settings.sounds = false;
    let day = rig.with(|_, f| f.now.date);
    assert!(rig.scores.put(Board {
        lang: "en".into(),
        text: 0,
        day,
        auto: true,
        card: None,
        scores: Vec::new()
    }));
    let VoiceSheet::Home(home) = rig.view().unwrap().sheet else {
        panic!("not Home");
    };
    let want = VoiceHome {
        model: Some(kx_module_api::Redacted::new(default.name.clone())),
        device: DeviceLabel::Auto(DeviceName::Cpu),
        compared: Some(day),
        history: 3,
        changed: 1,
        cloud: None,
        tabs: VoiceTab::ALL[..usize::from(ROWS)].to_vec(),
    };
    assert_eq!(home, want);
}

#[test]
fn the_home_list_with_no_model_names_none() {
    let mut rig = Rig::new();
    let VoiceSheet::Home(home) = rig.view().unwrap().sheet else {
        panic!("not Home");
    };
    assert_eq!((home.model, home.compared, home.changed), (None, None, 0));
}

#[test]
fn try_again_acts_on_the_home_list_as_the_flow_allows() {
    let mut rig = Rig::new();
    assert_eq!(rig.view().unwrap().acts, [PanelButton::Close]);
    rig.again = true;
    assert_eq!(
        rig.view().unwrap().acts,
        [PanelButton::Close, PanelButton::Again]
    );
    rig.click(&VoiceClick::Open(VoiceTab::Options));
    assert_eq!(
        rig.view().unwrap().acts,
        [PanelButton::Back, PanelButton::Close]
    );
}

#[test]
fn the_models_page_says_local_models_are_slow_once_the_default_is_not_for_this_pc() {
    let mut rig = on(VoiceTab::Models);
    let slow = |rig: &mut Rig| match rig.view().unwrap().sheet {
        VoiceSheet::Models(sheet) => sheet.slow,
        other => panic!("not Models: {other:?}"),
    };
    assert!(!slow(&mut rig), "32 GB fits the default");
    rig.devices = vec![cpu(1_024)];
    assert!(slow(&mut rig), "1 GB is under any model's job");
    rig.devices.clear();
    assert!(
        !slow(&mut rig),
        "nothing is said before the processor is read"
    );
}

#[test]
fn the_panel_names_the_language_in_front_with_its_code() {
    let mut rig = Rig::new();
    let lang = rig.view().unwrap().lang;
    assert_eq!((lang.name.as_str(), lang.iso.as_str()), ("English", "en"));
}

#[test]
fn the_panel_draws_nothing_while_closed() {
    let mut rig = Rig::new();
    rig.click(&VoiceClick::Button(PanelButton::Close));
    assert!(rig.view().is_none());
}

#[test]
fn history_names_a_cloud_texts_model_and_its_service_never_the_raw_pick() {
    let mut rig = Rig::new();
    let rules = crate::history::Rules {
        texts: true,
        max: 500,
        voice: false,
        voice_bytes: 0,
    };
    let listed = pick(first(), 0);
    for (take, pick) in [(1, "custom:whisper-1"), (2, listed.as_str())] {
        let kept = crate::flow::Kept {
            take,
            text: Redacted::new(Zeroizing::new(format!("texte {take}"))),
            lang: "fr".into(),
            model: Redacted::new(pick.into()),
        };
        let at = crate::history::Stamp {
            unix_ms: 1_794_657_600_000 + i64::from(take),
            offset_min: 0,
        };
        rig.history.keep(kept, at, &rules);
    }
    rig.click(&VoiceClick::Open(VoiceTab::History));
    let VoiceSheet::History(sheet) = rig.view().unwrap().sheet else {
        panic!("not History");
    };
    let named: Vec<_> = (sheet.rows.iter())
        .map(|r| (r.model.expose().clone(), r.cloud.clone()))
        .collect();
    let want = [
        (model(first(), 0).name.clone(), Some(first().shown())),
        ("whisper-1".to_owned(), Some(ServiceName::Custom)),
    ];
    assert_eq!(named, want);
}

#[test]
fn the_home_list_pages_its_six_pages_five_to_a_page_with_options_on_the_second() {
    let mut rig = Rig::new();
    let view = rig.view().unwrap();
    assert_eq!(view.pages, Pages { at: 0, count: 2 });
    let VoiceSheet::Home(home) = view.sheet else {
        panic!("not Home");
    };
    assert_eq!(home.tabs, VoiceTab::ALL[..usize::from(ROWS)]);
    rig.click(&VoiceClick::Page { back: false });
    let VoiceSheet::Home(home) = rig.view().unwrap().sheet else {
        panic!("not Home");
    };
    assert_eq!(home.tabs, [VoiceTab::Options]);
}

#[test]
fn a_cloud_picks_model_and_service_are_named_by_the_runs_table() {
    let held = with_rows(ROUTER);
    let picked = Redacted::new(pick_text("router-test", "openai/whisper-large-v3-turbo"));
    let named = shown_name(&picked, Some(&held));
    assert_eq!(named.expose(), "Whisper Large v3 Turbo");
    let service = service_of(&picked, Some(&held));
    assert_eq!(service, Some(ServiceName::Named("Router Test".into())));
    assert_eq!(shown_name(&picked, None), picked, "no table names no model");
    assert_eq!(service_of(&picked, None), None, "nor a service");
}
