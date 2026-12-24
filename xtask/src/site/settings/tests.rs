//! Tests of the settings' defaults, on a small owner and on the real ones.

use std::path::Path;

use super::super::app::App;
use super::super::faults::Faults;
use super::*;
use crate::test_support::TempDir;

const LANGS: [&str; 3] = ["en", "fr", "ar"];

/// The settings of one owner, `demo`, in `dir`.
fn demo(dir: &TempDir) -> Settings {
    let owner = dir.path().join("own/demo");
    std::fs::create_dir_all(&owner).unwrap();
    let defaults = [
        "wait_ms = 1500\ntwo_ms = 2000\nend_s = 0\nfast = true\nname = \"x\"\nhidden = 4\n",
        "pages = [[\"a\", \"b\"], [\"c\"], []]\n",
    ]
    .concat();
    std::fs::write(owner.join(DEFAULTS), defaults).unwrap();
    let row = |key: &str, rest: &str| {
        format!("[[rows]]\nkey = \"{key}\"\nsection = \"mouse\"\norder = 1\n{rest}\n")
    };
    let number = "kind = \"number\"\nunit = \"ms_as_seconds\"\nstep = 100";
    let never = "kind = \"number\"\nunit = \"seconds\"\nstep = 1\nnever = true";
    let page = [
        row("wait_ms", number),
        row("two_ms", number),
        row("end_s", never),
        row("fast", "kind = \"switch\""),
    ];
    std::fs::write(owner.join(PAGE), page.concat()).unwrap();
    Settings {
        root: dir.path().to_path_buf(),
        owners: vec!["own/{owner}".to_owned()],
    }
}

/// The app's own texts.
fn app() -> App {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let folder = crate::site::config::tests::shipped().app_texts;
    let langs = LANGS.map(str::to_owned);
    let mut faults = Faults::default();
    let read = App::read(&root, &folder, &langs, &mut faults).unwrap();
    faults.or(read).unwrap()
}

#[test]
fn a_default_is_said_with_its_unit_in_each_language() {
    let dir = TempDir::new("site-settings");
    let (settings, app) = (demo(&dir), app());
    let cases = [
        ("en", "demo-wait_ms", "1.5 s"),
        ("fr", "demo-wait_ms", "1,5 s"),
        ("ar", "demo-wait_ms", "1,5 ثانية"),
        ("ar", "demo-two_ms", "ثانيتان"),
        ("fr", "demo-end_s", "Jamais"),
        ("ar", "demo-fast", "يعمل"),
    ];
    for (lang, setting, want) in cases {
        assert_eq!(
            settings.say(app.texts(lang).unwrap(), setting).unwrap(),
            want.replace(' ', "\u{a0}"),
            "{lang} {setting}"
        );
    }
}

#[test]
fn a_list_is_said_as_how_many_things_its_pages_hold() {
    let dir = TempDir::new("site-settings");
    let (settings, app) = (demo(&dir), app());
    for lang in LANGS {
        let said = settings.say(app.texts(lang).unwrap(), "demo-pages");
        assert_eq!(said.as_deref(), Ok("3"), "{lang}");
    }
}

#[test]
fn data_takes_the_value_itself() {
    let dir = TempDir::new("site-settings");
    let settings = demo(&dir);
    assert_eq!(
        settings.raw("demo-wait_ms").unwrap(),
        serde_json::json!(1500)
    );
    assert_eq!(settings.raw("demo-hidden").unwrap(), serde_json::json!(4));
}

#[test]
fn an_unknown_key_or_one_without_words_is_refused() {
    let dir = TempDir::new("site-settings");
    let (settings, app) = (demo(&dir), app());
    for bad in [
        "demo-other",
        "none-wait_ms",
        "demo",
        "demo-name",
        "demo-hidden",
    ] {
        assert!(
            settings.say(app.texts("en").unwrap(), bad).is_err(),
            "{bad}"
        );
    }
    assert!(settings.raw("demo-other").is_err());
}

#[test]
fn a_number_is_said_in_the_apps_own_words_with_its_plural_form_and_stays_with_its_unit() {
    let app = app();
    let cases = [
        ("en", Value::from(800), Unit::MsAsSeconds, "0.8 s"),
        ("fr", Value::from(800), Unit::MsAsSeconds, "0,8 s"),
        ("ar", Value::from(800), Unit::MsAsSeconds, "0,8 ثانية"),
        ("ar", Value::from(2000), Unit::MsAsSeconds, "ثانيتان"),
        ("ar", Value::from(3000), Unit::MsAsSeconds, "3 ثوانٍ"),
        ("ar", Value::from(120), Unit::SecondsOrMinutes, "دقيقتان"),
        ("ar", Value::from(14), Unit::Days, "14 يومًا"),
        ("fr", Value::from(512), Unit::Mb, "512 Mo"),
        ("en", Value::from(1025), Unit::Mb, "1 GB"),
        ("en", Value::from(5000), Unit::Count, "5,000"),
    ];
    for (lang, value, unit, want) in cases {
        let said = number(app.texts(lang).unwrap(), &value, unit, false);
        let want = want.replace(' ', "\u{a0}");
        assert_eq!(said, Ok(want), "{lang} {value} {unit:?}");
    }
}

#[test]
fn the_real_hold_time_has_words_in_each_language() {
    let settings = Settings {
        root: Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
        owners: crate::site::config::tests::shipped().settings,
    };
    let (app, value) = (app(), settings.raw("mouse-hold_ms").unwrap());
    for lang in LANGS {
        let words = app.texts(lang).unwrap();
        let want = number(
            words,
            &Value::from(value.as_i64().unwrap()),
            Unit::MsAsSeconds,
            false,
        );
        assert_eq!(settings.say(words, "mouse-hold_ms"), want, "{lang}");
    }
}
