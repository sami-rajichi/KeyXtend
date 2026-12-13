//! The core over the absent adapters: layouts and keyboard start, and a letter, the language key and the shortcuts key
//! send nothing out and fail no module; the keyboard only says the letter did not reach the app.

use super::{CORE, absent_boot};
use kx_mod_keyboard::BoardSpec;
use kx_mod_keyboard::spec::RowKey;
use kx_module_api::ModuleState::Active;
use kx_module_api::Redacted;
use kx_module_api::ports::{FaceAction, InjectError, InputInjector, KeyId, Scan, TextRoute};
use kx_platform::absent::NoInjector;
use kx_platform::ships::{self, Ships};
use kx_test_support::tempdir::TempDir;
use std::sync::{Arc, Mutex, PoisonError};

/// The language key and the shortcuts key, as the shipped board names them.
const SYSTEM_KEYS: [&str; 2] = ["lang", "shortcuts"];

/// The absent injector, keeping each answer it gave.
#[derive(Default)]
struct Tally(Mutex<Vec<Result<(), InjectError>>>);

impl Tally {
    /// Keeps `answer` and gives it.
    fn kept(&self, answer: Result<(), InjectError>) -> Result<(), InjectError> {
        let mut answers = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        answers.push(answer);
        answer
    }

    /// Every answer so far.
    fn answers(&self) -> Vec<Result<(), InjectError>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl InputInjector for Tally {
    fn tap(&self, key: Scan) -> Result<(), InjectError> {
        self.kept(NoInjector.tap(key))
    }

    fn chord(&self, held: &[Scan], key: Scan) -> Result<(), InjectError> {
        self.kept(NoInjector.chord(held, key))
    }

    fn text(&self, text: &Redacted<String>, route: TextRoute) -> Result<(), InjectError> {
        self.kept(NoInjector.text(text, route))
    }

    fn target_app(&self) -> Option<String> {
        NoInjector.target_app()
    }

    fn front_window(&self) -> Option<u64> {
        NoInjector.front_window()
    }
}

/// The first letter key of the shipped board.
fn letter() -> String {
    let spec = BoardSpec::shipped().unwrap();
    let mut keys = (0..spec.rows.len()).flat_map(|r| spec.row_keys(r));
    keys.find_map(|k| match k {
        RowKey::Char { id, .. } => Some(id),
        RowKey::Named(_) => None,
    })
    .unwrap()
}

#[test]
fn the_core_runs_and_its_keys_send_nothing_over_the_absent_adapters() {
    let user = TempDir::new("os-core").unwrap();
    let tally = Arc::new(Tally::default());
    let (mut boot, _) = absent_boot(&user, &Ships::parse(CORE).unwrap(), tally.clone());
    boot.start().unwrap();
    for id in [letter().as_str()].into_iter().chain(SYSTEM_KEYS) {
        let tap = FaceAction::Tap {
            id: KeyId::new(id),
            back: false,
        };
        let _ = boot.hub.act(tap);
    }
    let (answers, refused) = (
        tally.answers(),
        Err(InjectError::Refused { sent: 0, total: 0 }),
    );
    let none_out = !answers.is_empty() && answers.iter().all(|a| *a == refused);
    assert!(
        none_out,
        "the letter was tried and nothing went out: {answers:?}"
    );
    for id in ships::CORE {
        assert_eq!(boot.kernel.state(id), Some(Active), "{id}");
    }
    // A failed module's notice offers Try again; the keyboard's word about the lost letter does not.
    let failed: Vec<_> = boot
        .hub
        .take_notices()
        .into_iter()
        .filter(|n| n.retry)
        .collect();
    assert!(failed.is_empty(), "no module failed: {failed:?}");
}
