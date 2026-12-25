//! The `[news]` settings: the agreed defaults, every range's ends, the three answers and the page's two rows.

use super::*;
use kx_module_api::page::{Control, SubPage};
use kx_test_support::page::OwnerPage;
use toml::Value;

/// The defaults with `key` set to `value`.
fn with(key: &str, value: impl Into<Value>) -> toml::Table {
    let mut t: toml::Table = SPEC.defaults.parse().unwrap();
    t.insert(key.to_owned(), value.into());
    t
}

/// True when the table is taken.
fn taken(t: &toml::Table) -> bool {
    validate_as::<NewsSettings>(t).is_ok()
}

#[test]
fn the_defaults_ask_first_and_look_weekly() {
    assert!(SPEC.is_consistent());
    let s: NewsSettings = SPEC.defaults_as().unwrap();
    assert_eq!((s.look, s.looked_at), (Look::Ask, NEVER));
    assert_eq!((s.every_days, s.retry_h), (7, 24));
    assert_eq!(s.every(), Duration::from_hours(168));
    assert_eq!(s.retry(), Duration::from_hours(24));
    assert_eq!(s.check_every(), Duration::from_hours(1));
}

#[test]
fn each_range_takes_its_ends_and_refuses_past_them() {
    let ends: [(&str, i64, i64); 5] = [
        (
            "every_days",
            (*EVERY_DAYS.start()).into(),
            (*EVERY_DAYS.end()).into(),
        ),
        (
            "retry_h",
            (*RETRY_H.start()).into(),
            (*RETRY_H.end()).into(),
        ),
        (
            "check_s",
            (*CHECK_S.start()).into(),
            (*CHECK_S.end()).into(),
        ),
        (
            "wait_s",
            (*NewsAsk::WAIT_S.start()).into(),
            (*NewsAsk::WAIT_S.end()).into(),
        ),
        (
            "job_mb",
            (*NewsAsk::JOB_MB.start()).into(),
            (*NewsAsk::JOB_MB.end()).into(),
        ),
    ];
    for (key, low, high) in ends {
        assert!(taken(&with(key, low)) && taken(&with(key, high)), "{key}");
        assert!(!taken(&with(key, low - 1)), "{key} under");
        assert!(!taken(&with(key, high + 1)), "{key} over");
    }
    assert!(taken(&with(LOOKED_AT_KEY, i64::MAX)));
    assert!(!taken(&with(LOOKED_AT_KEY, -1)));
}

#[test]
fn look_is_one_of_three_words() {
    for word in ["ask", "on", "off"] {
        assert!(taken(&with(LOOK_KEY, word)), "{word}");
    }
    for bad in ["", "On", "yes", "weekly"] {
        assert!(!taken(&with(LOOK_KEY, bad)), "{bad}");
    }
    assert!(!taken(&with(LOOK_KEY, true)));
}

#[test]
fn the_about_page_holds_the_button_and_the_switch_and_the_owner_takes_both_words() {
    let hidden = [
        "every_days",
        "retry_h",
        "check_s",
        "wait_s",
        "job_mb",
        "looked_at",
    ];
    let page = OwnerPage::of(&SPEC);
    page.assert_keys(&[], &[], &hidden);
    assert_eq!(page.sub_keys(SubPage::About), ["look_now", "look"]);
    let Control::Worded { off, on } = &page.row(LOOK_KEY).control else {
        panic!("the switch holds two words");
    };
    assert_eq!((off.as_str(), on.as_str()), (LOOK_OFF, LOOK_ON));
    for (word, look) in [(LOOK_OFF, Look::Off), (LOOK_ON, Look::On)] {
        assert_eq!(Value::try_from(look), Ok(Value::from(word)));
    }
}

#[test]
fn an_ask_holds_the_tables_address_and_the_settings_limits() {
    let (s, table) = (
        SPEC.defaults_as::<NewsSettings>().unwrap(),
        Table::shipped().unwrap(),
    );
    let ask = s.ask(&table);
    assert_eq!(ask.check(), Ok(()));
    assert_eq!(
        (ask.address, ask.max_bytes),
        (table.address, table.max_bytes)
    );
    assert_eq!((ask.wait_s, ask.job_mb), (s.wait_s, s.job_mb));
}
