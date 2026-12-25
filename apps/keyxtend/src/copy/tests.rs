use super::*;
use kx_platform_fake::FakeInstance;

mod blind;
mod ending;
mod hanging;
mod props;
mod three;

/// Three tries, 7 ms apart, with no wait for an ending copy.
const REACH: Reach = Reach {
    tries: 3,
    wait: Duration::from_millis(7),
    ending: Duration::ZERO,
    kill_wait: Duration::from_millis(5),
};

/// Has `claim` listen as a copy that works: it takes each command and answers at once.
fn answers(claim: &mut Box<dyn Claim>) {
    claim.listen(Box::new(|a| a.answer.give())).unwrap();
}

/// Starts a copy in `session` that never waits; it records each pause instead.
fn run(session: &FakeInstance, command: Command, pauses: &mut Vec<Duration>) -> Start {
    start(session, command, REACH, |d| pauses.push(d))
}

#[test]
fn the_first_copy_runs_and_holds_the_session() {
    let session = FakeInstance::new();
    let mut pauses = Vec::new();
    let first = run(&session, Command::Show, &mut pauses);
    assert!(matches!(first, Start::Run { ended: false, .. }));
    assert!(session.claim().is_err(), "the session is held");
    assert_eq!(pauses, []);
}

#[test]
fn quit_with_no_copy_running_starts_nothing() {
    let session = FakeInstance::new();
    let mut pauses = Vec::new();
    assert!(matches!(
        run(&session, Command::Quit, &mut pauses),
        Start::Done
    ));
    assert!(session.claim().is_ok(), "nothing kept the session");
    assert!(session.sent().is_empty() && pauses.is_empty());
}

#[test]
fn a_later_copy_hands_its_command_over_and_ends() {
    let session = FakeInstance::new();
    let mut claim = session.claim().unwrap();
    answers(&mut claim);
    for command in Command::ALL {
        let mut pauses = Vec::new();
        let later = run(&session.clone(), command, &mut pauses);
        assert!(matches!(later, Start::Done), "{command:?}");
        assert!(pauses.is_empty(), "the first try reached it");
    }
    assert_eq!(session.sent(), Command::ALL, "each once");
    assert_eq!(session.ends(), 0, "a copy that answers is never ended");
}

#[test]
fn a_copy_that_never_listens_is_tried_then_given_up() {
    let session = FakeInstance::new();
    let _claim = session.claim().unwrap();
    let mut pauses = Vec::new();
    let later = run(&session.clone(), Command::Show, &mut pauses);
    assert!(matches!(later, Start::Unanswered(UiError::NoWindow)));
    assert_eq!(pauses, [REACH.wait; 2], "a pause between each two tries");
    assert_eq!(session.sent(), []);
    assert_eq!(session.ends(), 0, "not quitting, so not ended");
}

#[test]
fn a_copy_that_listens_during_the_tries_gets_the_command() {
    let session = FakeInstance::new();
    let mut claim = session.claim().unwrap();
    let mut pauses = Vec::new();
    let later = start(&session.clone(), Command::Show, REACH, |d| {
        pauses.push(d);
        answers(&mut claim);
    });
    assert!(matches!(later, Start::Done));
    assert_eq!(pauses, [REACH.wait], "the second try reached it");
    assert_eq!(session.sent(), [Command::Show]);
}

#[test]
fn the_reach_follows_the_ui_defaults() {
    let settings = UiSettings::from_defaults().unwrap();
    let reach = Reach::of(&settings);
    assert_eq!(reach.tries, settings.send_tries);
    assert_eq!(reach.wait, Duration::from_millis(settings.send_wait_ms));
    assert_eq!(reach.ending, Duration::from_millis(settings.end_wait_ms));
    let kill_wait = Duration::from_millis(settings.kill_wait_ms);
    assert_eq!(reach.kill_wait, kill_wait);
}

#[test]
fn a_copy_that_quits_during_the_tries_leaves_the_session_to_this_one() {
    let session = FakeInstance::new();
    let mut held = Some(session.claim().unwrap());
    let later = start(&session.clone(), Command::Show, REACH, |_| {
        drop(held.take());
    });
    assert!(
        matches!(later, Start::Run { ended: false, .. }),
        "this copy runs"
    );
    assert_eq!(session.sent(), []);
}

#[test]
fn quit_finds_nothing_once_the_running_copy_has_gone() {
    let session = FakeInstance::new();
    let mut held = Some(session.claim().unwrap());
    let later = start(&session.clone(), Command::Quit, REACH, |_| {
        drop(held.take());
    });
    assert!(matches!(later, Start::Done));
    assert!(session.claim().is_ok(), "nothing kept the session");
}

/// A settings file whose `[ui]` section is `ui`, with its version line.
fn file(ui: &str) -> toml::Table {
    format!("[ui]\nversion = 1\n{ui}").parse().unwrap()
}

/// The reach a peeked settings `file` gives, through its `[ui]` section as the app reads it.
fn reach(file: Option<&toml::Table>) -> Reach {
    let ui = kx_settings::peek_section::<UiSettings>(file, kx_ui::ID, &kx_ui::SPEC);
    Reach::of(&ui.unwrap())
}

#[test]
fn the_reach_follows_the_users_file() {
    let ui = "send_tries = 3\nsend_wait_ms = 40\nend_wait_ms = 400\nkill_wait_ms = 30";
    let got = reach(Some(&file(ui)));
    assert_eq!(got.tries, 3);
    assert_eq!(got.wait, Duration::from_millis(40));
    assert_eq!(got.ending, Duration::from_millis(400));
    assert_eq!(got.kill_wait, Duration::from_millis(30));
}

#[test]
fn a_bad_or_missing_ui_section_gives_the_defaults() {
    let defaults = Reach::of(&UiSettings::from_defaults().unwrap());
    for f in [
        None,
        Some(file("send_tries = 0")),
        Some(file("send_wait_ms = \"x\"")),
        Some(file("end_wait_ms = -1")),
        Some(file("kill_wait_ms = 0")),
        Some(toml::Table::new()),
    ] {
        assert_eq!(reach(f.as_ref()), defaults, "{f:?}");
    }
}
