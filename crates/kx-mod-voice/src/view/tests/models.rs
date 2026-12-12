//! The Models page's list on the find row (P13.5 design §5): All holds the local rows, the other files, then each
//! service's models; the local lines show under This PC alone, and the cloud band takes a row's place under All while
//! nothing is searched; and no chip or search shows a model that cannot serve the language in front.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    CloudBand, LayoutChanged, ModelsSheet, ServiceMark, VoiceClick, VoicePanel, VoiceSheet,
    VoiceTab,
};

use crate::models::table;
use crate::panel::rig::{ALL_ROWS, Rig, cpu};
use crate::panel::{Choice, Key, Panel};
use crate::services::{self, Service};
use crate::view::find::tests::{OTHER, rig_on};

/// The Models page as drawn.
fn sheet(view: &VoicePanel) -> &ModelsSheet {
    match &view.sheet {
        VoiceSheet::Models(sheet) => sheet,
        other => panic!("not Models: {other:?}"),
    }
}

/// The Models page drawn after a click on chip `at`.
fn under(rig: &mut Rig, at: u8) -> VoicePanel {
    rig.click(&VoiceClick::Chip(at));
    rig.view().unwrap()
}

/// `iso` in front, named `name`.
fn front(rig: &mut Rig, iso: &str, name: &str) {
    rig.front = LayoutChanged {
        iso: iso.into(),
        name: name.into(),
        ..rig.front.clone()
    };
}

#[test]
fn all_lists_the_local_rows_in_order_the_other_files_then_each_services_models_in_the_cloud_pages_order()
 {
    let mut rig = rig_on(&["openrouter", "groq"]);
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    under(&mut rig, 0);
    let order = table().unwrap().order("en");
    let mut want: Vec<Key> = (order.rows.iter())
        .map(|r| Key::Model(Choice::Row(r.id.clone())))
        .collect();
    want.push(Key::Model(Choice::File(OTHER.into())));
    let on =
        |(row, mark): (&Service, ServiceMark)| (mark != ServiceMark::Off).then(|| row.id.clone());
    let ids: Vec<String> = rig.with(|_, f| Panel::services(f).into_iter().filter_map(on).collect());
    for row in ids
        .iter()
        .filter_map(|id| services::table().unwrap().get(id))
    {
        let knows = row.models.iter().filter(|m| m.code("en").is_some());
        want.extend(knows.map(|m| Key::Cloud {
            service: row.id.clone(),
            model: Redacted::new(m.id.clone()),
        }));
    }
    assert_eq!(rig.panel.shown, want);
}

#[test]
fn the_local_lines_show_under_this_pc_alone_and_no_band_while_a_service_is_on() {
    let mut rig = rig_on(&["groq"]);
    rig.devices = vec![cpu(1_024)];
    let view = rig.view().unwrap();
    let pc = sheet(&view);
    assert!(
        pc.best.is_some() && pc.slow && pc.folder.is_some(),
        "This PC"
    );
    assert_eq!(pc.band, None);
    for at in [0, 2] {
        let view = under(&mut rig, at);
        let s = sheet(&view);
        let local = (&s.best, s.untested, s.slow, &s.folder, &s.offer);
        assert_eq!(local, (&None, false, false, &None, &None), "chip {at}");
        assert_eq!(s.band, None, "chip {at}: its models list instead");
    }
    front(&mut rig, "de", "Deutsch");
    assert!(
        sheet(&under(&mut rig, 1)).untested,
        "no tested German order"
    );
    assert!(!sheet(&under(&mut rig, 0)).untested);
}

#[test]
fn the_band_shows_under_all_only_while_nothing_is_searched() {
    let mut rig = Rig::foldered();
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    let band = |rig: &mut Rig| sheet(&rig.view().unwrap()).band;
    under(&mut rig, 0);
    rig.with(|p, f| p.find_write("whisper", f));
    assert_eq!(band(&mut rig), None, "searched");
    rig.with(|p, _| p.find_clear());
    assert_eq!(band(&mut rig), Some(CloudBand::Off));
    rig.with(|p, f| p.find_write("  ", f));
    assert_eq!(band(&mut rig), Some(CloudBand::Off), "blanks are no search");
    assert_eq!(sheet(&under(&mut rig, 1)).band, None, "This PC");
}

#[test]
fn cloud_off_or_no_service_on_shows_the_band_under_all_after_the_local_rows() {
    let mut rig = Rig::foldered();
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    rig.view();
    let local = rig.panel.shown.clone();
    assert!(local.iter().all(|k| matches!(k, Key::Model(_))) && !local.is_empty());
    for (on, band) in [(false, CloudBand::Off), (true, CloudBand::NoneOn)] {
        rig.settings.cloud = on;
        let view = under(&mut rig, 0);
        assert_eq!(sheet(&view).band, Some(band), "cloud {on}");
        let mut want = local.clone();
        want.push(Key::Plain);
        assert_eq!(
            rig.panel.shown, want,
            "the band where the cloud rows would be"
        );
    }
}

#[test]
fn the_band_takes_the_last_rows_place_or_starts_a_page_of_its_own() {
    let mut rig = Rig::foldered();
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    under(&mut rig, 0);
    let rows = rig.panel.shown.len() - 1;
    rig.click(&VoiceClick::Rows(u8::try_from(rows + 1).unwrap()));
    let one = rig.view().unwrap();
    assert_eq!(
        (one.pages.count, sheet(&one).rows.len()),
        (1, rows),
        "room for it"
    );
    assert_eq!(sheet(&one).band, Some(CloudBand::Off));
    rig.click(&VoiceClick::Rows(u8::try_from(rows).unwrap()));
    let full = rig.view().unwrap();
    assert_eq!(
        (full.pages.count, sheet(&full).band),
        (2, None),
        "a full page"
    );
    rig.click(&VoiceClick::Page { back: false });
    let next = rig.view().unwrap();
    assert!(sheet(&next).rows.is_empty() && sheet(&next).band == Some(CloudBand::Off));
    assert_eq!(rig.panel.shown, [Key::Plain], "a click there does nothing");
}

/// True when the model `key` names can serve language `iso`; an other file may, while its facts are unread.
fn serves(key: &Key, iso: &str) -> bool {
    match key {
        Key::Model(Choice::Row(id)) => table().unwrap().order(iso).rows.iter().any(|r| &r.id == id),
        Key::Model(Choice::File(_)) => true,
        Key::Cloud { service, model } => {
            let row = services::table().unwrap().get(service);
            let model = row.and_then(|r| r.model(model.expose()));
            model.is_some_and(|m| m.code(iso).is_some())
        }
        _ => false,
    }
}

/// The names of the shipped models, local and of services `on`, that cannot serve `iso`.
fn unserved(iso: &str, on: &[&str]) -> (Vec<String>, Vec<String>) {
    let order = table().unwrap().order(iso);
    let local = (table().unwrap().rows().iter())
        .filter(|r| !order.rows.iter().any(|o| o.id == r.id))
        .map(|r| r.name.clone());
    let rows = on
        .iter()
        .filter_map(|id| services::table().unwrap().get(id));
    let cloud = rows.flat_map(|r| r.models.iter().filter(|m| m.code(iso).is_none()));
    (local.collect(), cloud.map(|m| m.name.clone()).collect())
}

#[test]
fn a_model_that_cannot_serve_the_language_shows_under_no_chip_or_search() {
    let on = ["groq", "openrouter"];
    let mut rig = rig_on(&on);
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    let (ar, de) = (unserved("ar", &on), unserved("de", &on));
    assert!(
        !ar.0.is_empty() && !de.1.is_empty(),
        "a local and a cloud one to hide"
    );
    for (iso, name, (local, cloud)) in [("ar", "العربية", ar), ("de", "Deutsch", de)] {
        front(&mut rig, iso, name);
        let chips = rig.view().map(|v| sheet(&v).find.chips.len()).unwrap();
        for at in 0..u8::try_from(chips).unwrap() {
            for text in [""]
                .into_iter()
                .chain(local.iter().chain(&cloud).map(String::as_str))
            {
                rig.with(|p, _| p.find_clear());
                rig.with(|p, f| p.find_write(text, f));
                let view = under(&mut rig, at);
                let shown = &rig.panel.shown;
                assert!(
                    shown.iter().all(|k| serves(k, iso)),
                    "{iso} chip {at}: {text}"
                );
                assert!(
                    text.is_empty() || sheet(&view).find.none,
                    "{iso} chip {at}: {text}"
                );
            }
        }
    }
}
