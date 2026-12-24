//! The `[kernel]` page file against the design's Features and system rows and the owner's review.

use super::*;
use kx_module_api::page::{Action, Choices, Control, SIGN_IN, Section, SubPage};
use kx_test_support::page::{Expected, OwnerPage, reach_ends};
use toml::Value;

/// The design's main rows, in order: the start at sign-in (P14), `features`, which opens the Features page, the folder,
/// `quit`, which quits on every system (P15), and `about`, last, which opens the About page (P14). They fill one page.
const MAIN: &[Expected<'static>] = &[(
    Section::System,
    &[SIGN_IN, "features", "settings_folder", "quit", "about"],
)];
/// The design's Advanced rows, in order.
const ADVANCED: &[Expected<'static>] = &[(Section::System, &["log_level", "log_max_mb"])];
/// The switched-off list, which is the Features page's, and the kept copies, the owner's Hide pick.
const ABSENT: [&str; 2] = ["disabled", "kept_copies"];

#[test]
fn page_rows_kernel() {
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(MAIN, ADVANCED, &ABSENT);
    page.assert_reach(&[reach_ends("log_max_mb", MIN_LOG_MB, MAX_LOG_MB)]);
}

#[test]
fn page_rows_kernel_list_every_log_level_in_order() {
    let page = OwnerPage::of(&SPEC);
    let levels: Vec<Value> = LOG_LEVELS.iter().map(|l| Value::from(*l)).collect();
    let control = &page.row("log_level").control;
    let listed = matches!(control, Control::Choice(Choices::Listed(c)) if *c == levels);
    assert!(listed, "{control:?}");
}

#[test]
fn the_start_at_sign_in_is_a_switch_on_by_default() {
    let page = OwnerPage::of(&SPEC);
    assert_eq!(page.row(SIGN_IN).control, Control::Switch);
    assert!(KernelSettings::from_defaults().unwrap().sign_in);
}

#[test]
fn the_last_row_opens_the_about_page_whose_rows_open_pages_or_say_something() {
    let page = OwnerPage::of(&SPEC);
    assert_eq!(
        page.row("about").control,
        Control::Opens(SubPage::About),
        "the sub-page"
    );
    let rows = [
        ("maker", Control::Button(Action::MakerPage)),
        ("website", Control::Button(Action::Website)),
        ("problems", Control::Button(Action::ProblemPage)),
        ("licence", Control::Text),
        ("parts", Control::Button(Action::Licences)),
    ];
    assert_eq!(
        page.sub_keys(SubPage::About),
        rows.each_ref().map(|(k, _)| *k)
    );
    for (key, control) in rows {
        assert_eq!(page.row(key).control, control, "{key}");
    }
}
