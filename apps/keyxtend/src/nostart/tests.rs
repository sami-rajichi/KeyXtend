//! Who is told that a start failed, how often and in which words; a fake alert, so no window ever opens.

use super::*;
use kx_platform::absent::NoAlert;
use kx_platform::ui::UiError;
use kx_platform_fake::FakeAlert;

/// What the person sees when a copy started for `command` ended as `end`, on a French Windows.
fn seen(end: End, command: Command, shipped: bool) -> usize {
    let alert = FakeAlert::new("fr-FR");
    tell(end, command, shipped, &alert, HostOs::Windows);
    alert.shown().len()
}

#[test]
fn a_copy_that_was_to_show_and_never_came_up_tells_once() {
    for command in [Command::Show, Command::Settings] {
        assert_eq!(seen(End::Never, command, true), 1, "{command:?}");
    }
}

#[test]
fn quit_and_a_copy_that_came_up_or_did_its_work_tell_nothing() {
    assert_eq!(seen(End::Never, Command::Quit, true), 0);
    for command in Command::ALL {
        for end in [End::Well, End::Failed] {
            assert_eq!(seen(end, command, true), 0, "{end:?} {command:?}");
        }
    }
}

#[test]
fn a_hidden_run_or_a_build_people_never_get_tells_nothing() {
    let hidden = End::Never.of_run(true);
    assert_eq!(seen(hidden, Command::Show, true), 0, "hidden");
    assert_eq!(End::Never.of_run(false), End::Never);
    assert_eq!(End::Well.of_run(true), End::Well);
    assert_eq!(seen(End::Never, Command::Show, false), 0, "a test build");
}

#[test]
fn only_a_copy_that_ended_well_did_not_fail() {
    assert!(!End::Well.failed());
    assert!(End::Failed.failed() && End::Never.failed());
}

#[test]
fn the_words_name_the_app_and_both_windows_own_keyboard_in_the_systems_language() {
    let said = [
        (
            "en-US",
            false,
            [
                "could not start",
                "Settings, Accessibility (Ease of Access on Windows 10), Keyboard",
            ],
        ),
        (
            "fr-FR",
            false,
            [
                "n’a pas pu démarrer",
                "Paramètres, Accessibilité (Options d’ergonomie sous Windows 10), Clavier",
            ],
        ),
        (
            "ar-TN",
            true,
            [
                "تعذّر بدء تشغيل",
                "ثم إمكانية الوصول (أو «سهولة الوصول» في Windows 10)، ثم لوحة المفاتيح",
            ],
        ),
    ];
    for (tag, rtl, parts) in said {
        let alert = FakeAlert::new(tag);
        tell(End::Never, Command::Show, true, &alert, HostOs::Windows);
        let shown = alert.shown().remove(0);
        assert_eq!(
            (shown.title.as_str(), shown.rtl),
            ("KeyXtend", rtl),
            "{tag}"
        );
        assert!(
            parts.iter().all(|p| shown.text.contains(p)),
            "{tag}: {shown:?}"
        );
    }
}

#[test]
fn a_language_the_app_does_not_speak_or_none_gets_the_english_words() {
    let english = words("en", HostOs::Windows);
    assert_eq!(words("", HostOs::Windows), english);
    assert_eq!(words("de-DE", HostOs::Windows), english);
}

#[test]
fn a_refused_message_and_a_system_with_none_end_quietly() {
    let refused = FakeAlert::new("en").refusing(UiError::NoWindow);
    tell(End::Never, Command::Show, true, &refused, HostOs::Windows);
    assert_eq!(refused.shown().len(), 1, "asked once, never again");
    tell(End::Never, Command::Show, true, &NoAlert, HostOs::Linux);
}
