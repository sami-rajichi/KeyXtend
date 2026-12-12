//! The find row's chips and filter (P13.5 design §5): All, This PC, then each service switched on in the Cloud page's
//! order; each chip keeps its own rows, and a row matches by its name, maker or service in any case.

use kx_module_api::ports::{Fingerprint, ModelChip, ModelRow, ServiceName, VoiceClick, VoiceTab};

use super::{found, narrow, query};
use crate::models::table;
use crate::panel::rig::{Rig, TYPED, model_file};
use crate::panel::{Choice, Find, Key, Panel};
use crate::services::tests::shipped::{entry, service};

/// An other file in the folder, which no row names.
pub(crate) const OTHER: &str = "Mon-Modele.bin";
/// The other file's size.
const OTHER_BYTES: u64 = 1_000;

/// Its chip.
fn chip(id: &str) -> ModelChip {
    ModelChip::Service(service(id).shown())
}

/// English in front, cloud on with services `on` switched on and an other file in the folder, on the Models page.
pub(crate) fn rig_on(on: &[&str]) -> Rig {
    let mut rig = Rig::foldered();
    rig.settings.cloud = true;
    let entries: Vec<String> = on.iter().map(|id| entry(service(id), "")).collect();
    let value = toml::Value::Table(entries.join("\n").parse().unwrap());
    rig.settings = rig.settings.with("services", value).unwrap();
    rig.scan(vec![model_file(OTHER, OTHER_BYTES)]);
    rig.print(
        OTHER,
        OTHER_BYTES,
        Fingerprint::new([7; Fingerprint::BYTES]),
    );
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    rig
}

/// The page's whole list for the language in front: the local rows and other files, then the cloud rows.
pub(crate) fn list(rig: &mut Rig) -> Vec<(Key, ModelRow)> {
    rig.with(|p, f| {
        let local = p.model_list(f).into_iter();
        let local = local.map(|(choice, row)| (Key::Model(choice), row));
        local.chain(Panel::cloud_list(f)).collect()
    })
}

/// The rows of `list` that `chip` shows and whose name, maker or service holds `text`, as the search line folds it.
fn searched(list: Vec<(Key, ModelRow)>, chip: &ModelChip, text: &str) -> Vec<(Key, ModelRow)> {
    narrow(list, chip, &query(text))
}

/// The rows of `list` that `keep` keeps, in order.
fn only(list: &[(Key, ModelRow)], keep: impl Fn(&Key, &ModelRow) -> bool) -> Vec<(Key, ModelRow)> {
    list.iter().filter(|(k, r)| keep(k, r)).cloned().collect()
}

/// The row's service's name, for a cloud model.
fn service_of(row: &ModelRow) -> Option<&ServiceName> {
    row.cloud.as_ref().map(|c| &c.service)
}

/// A local row's maker, from its credit.
fn maker(key: &Key) -> Option<&'static str> {
    let Key::Model(Choice::Row(id)) = key else {
        return None;
    };
    table().unwrap().get(id).map(|r| r.credit.as_str())
}

/// True when `text` holds `part`, both lowered as plain ASCII.
fn has(text: &str, part: &str) -> bool {
    text.to_ascii_lowercase()
        .contains(&part.to_ascii_lowercase())
}

#[test]
fn all_keeps_every_row_this_pc_the_local_ones_and_a_service_its_own() {
    let mut rig = rig_on(&["groq", "openrouter"]);
    let all = list(&mut rig);
    assert_eq!(searched(all.clone(), &ModelChip::All, ""), all);
    let local = searched(all.clone(), &ModelChip::Local, "");
    assert!(
        local
            .iter()
            .any(|(k, _)| *k == Key::Model(Choice::File(OTHER.into())))
    );
    assert_eq!(local, only(&all, |k, _| matches!(k, Key::Model(_))));
    let groq = searched(all.clone(), &chip("groq"), "");
    assert!(!groq.is_empty() && groq.len() < all.len() - local.len());
    let mine = |r: &ModelRow| service_of(r) == Some(&service("groq").shown());
    assert_eq!(groq, only(&all, |_, r| mine(r)));
}

#[test]
fn a_row_matches_by_its_shown_name_in_any_case_under_its_chip() {
    let mut rig = rig_on(&["groq", "openrouter"]);
    let all = list(&mut rig);
    let named = searched(all.clone(), &ModelChip::All, "wHiSpEr");
    assert_eq!(named, only(&all, |_, r| has(r.name.expose(), "whisper")));
    assert!(
        named.iter().any(|(_, r)| r.cloud.is_none())
            && named.iter().any(|(_, r)| r.cloud.is_some())
    );
    let local = searched(all.clone(), &ModelChip::Local, "wHiSpEr");
    assert_eq!(local, only(&named, |k, _| matches!(k, Key::Model(_))));
    let file = searched(all, &ModelChip::All, "mon-MODELE");
    assert_eq!(file.len(), 1, "an other file by its own name");
}

#[test]
fn a_local_row_matches_by_its_maker_and_a_cloud_one_by_its_service_in_any_case() {
    let mut rig = rig_on(&["groq", "openrouter"]);
    let all = list(&mut rig);
    let made = searched(all.clone(), &ModelChip::All, "nViDiA");
    assert!(!made.is_empty(), "NVIDIA's models know English");
    assert_eq!(
        made,
        only(&all, |k, _| maker(k).is_some_and(|m| has(m, "nvidia")))
    );
    assert!(
        made.iter().all(|(_, r)| !has(r.name.expose(), "nvidia")),
        "found by maker alone"
    );
    let sent = searched(all.clone(), &ModelChip::All, "gRoQ");
    let groq = service("groq").shown();
    assert!(!sent.is_empty() && sent.iter().all(|(_, r)| service_of(r) == Some(&groq)));
    assert!(
        sent.iter().all(|(_, r)| !has(r.name.expose(), "groq")),
        "found by service alone"
    );
    let openai = searched(all, &ModelChip::All, "openai");
    assert!(
        !openai.is_empty() && openai.iter().all(|(k, _)| maker(k).is_some()),
        "OpenAI's local models, and no maker for a cloud model"
    );
}

#[test]
fn digits_typed_in_either_arabic_indic_set_match_plain_digits() {
    let mut rig = rig_on(&["groq", "openrouter"]);
    let all = list(&mut rig);
    for (typed, plain) in [("٠.٦", "0.6"), ("۱.۷", "1.7"), ("V٣", "v3"), ("v۳", "V3")] {
        let kept = searched(all.clone(), &ModelChip::All, typed);
        assert!(!kept.is_empty(), "{plain}");
        assert_eq!(
            kept,
            searched(all.clone(), &ModelChip::All, plain),
            "{typed}"
        );
    }
}

/// A find row holding `text`, on All.
fn typed(text: &str) -> Find {
    let mut find = Find::default();
    find.write(text, text.len());
    find
}

#[test]
fn a_search_with_no_match_says_so_and_an_empty_one_never_does() {
    let mut rig = rig_on(&["groq"]);
    let all = list(&mut rig);
    // Nothing kept, nothing matched, and a search typed.
    let mut seen = |find: &Find, list: &[(Key, ModelRow)]| {
        let found = rig.with(|_, f| found(find, list.to_vec(), f));
        (found.list.is_empty(), found.row.none, found.searched)
    };
    assert_eq!(seen(&typed(TYPED), &all), (true, true, true));
    let none = (true, false, false);
    assert_eq!(
        seen(&Find::default(), &[]),
        none,
        "nothing typed, nothing listed"
    );
    assert_eq!(seen(&typed("  "), &[]), none, "blanks alone are no search");
    assert_eq!(seen(&typed("whisper"), &all), (false, false, true));
}

#[test]
fn the_chips_are_all_this_pc_then_each_service_on_in_the_cloud_pages_order() {
    let mut rig = rig_on(&["openrouter", "groq", "custom"]);
    let want = [
        ModelChip::All,
        ModelChip::Local,
        chip("groq"),
        chip("custom"),
        chip("openrouter"),
    ];
    assert_eq!(
        rig.with(|_, f| Panel::chips(f)),
        want,
        "an Off service has no chip"
    );
    rig.settings.cloud = false;
    let alone = [ModelChip::All, ModelChip::Local];
    assert_eq!(rig.with(|_, f| Panel::chips(f)), alone, "cloud off");
    rig.settings.cloud = true;
    rig.hidden = true;
    assert_eq!(rig.with(|_, f| Panel::chips(f)), alone, "a hidden run");
}

#[test]
fn the_find_row_names_its_chips_the_chosen_place_and_the_line_in_utf16_units() {
    let mut rig = rig_on(&["groq"]);
    let mut find = typed("مرحبا 𝄞");
    let chips = rig.with(|_, f| Panel::chips(f));
    find.choose(&chip("groq"));
    let row = rig.with(|_, f| found(&find, Vec::<(Key, ModelRow)>::new(), f).row);
    assert_eq!((row.chips, row.chip), (chips, 2));
    assert_eq!(row.text.expose(), "مرحبا 𝄞");
    assert_eq!(
        *row.caret.expose(),
        8,
        "five letters, a space and a surrogate pair"
    );
    assert!(!row.aimed);
}
