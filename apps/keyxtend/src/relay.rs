//! Hands a later copy's commands to the hub. The app listens right after it claims the session, before the hub
//! exists, so commands that come first wait here, in order, until `attach`; past the start's set time each keeps its
//! answer too.

use kx_platform::ui::{Answer, Asked, Command};
use kx_ui::{Hub, Starting};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Where commands go now.
enum Stage {
    /// No hub yet: this copy's start, and the commands so far, oldest first, each with the answer it still owes.
    Early(Starting, Vec<(Command, Option<Answer>)>),
    /// Straight to the hub.
    Hub(Arc<Hub>),
}

/// The running copy's listener; share it in an `Arc` with the claim.
pub struct Relay(Mutex<Stage>);

impl Relay {
    /// The listener of a copy whose own command line asked for `command`, through the system's entry when `sign_in`,
    /// and whose `start` begins now. A plain start keeps the state the last run left, so only Settings, and the Show of
    /// a sign-in (ADR-0110), wait for the hub.
    #[must_use]
    pub fn started(command: Command, sign_in: bool, start: Starting) -> Self {
        let own = sign_in || command == Command::Settings;
        let waiting = own.then_some((command, None)).into_iter().collect();
        Self(Mutex::new(Stage::Early(start, waiting)))
    }

    /// Hands a later copy's command to the hub, which answers it, or keeps it until the hub is attached: answered at
    /// once in the start's set time, and past it only as the hub answers, so a start that hangs may be ended.
    pub fn hear(&self, asked: Asked) {
        let mut stage = self.lock();
        match &mut *stage {
            Stage::Early(start, waiting) => {
                let Asked { command, answer } = asked;
                let owed = if start.runs() {
                    answer.give();
                    None
                } else {
                    Some(answer)
                };
                waiting.push((command, owed));
            }
            Stage::Hub(hub) => hub.asked(asked),
        }
    }

    /// Hands the start and the waiting commands to `hub`, in order, then every later one. The lock keeps that order
    /// while a command runs, so a `hear` waits for it: Quit's may write the `[ui]` settings file, and the hub never
    /// calls back here.
    pub fn attach(&self, hub: &Arc<Hub>) {
        let mut stage = self.lock();
        let before = std::mem::replace(&mut *stage, Stage::Hub(Arc::clone(hub)));
        if let Stage::Early(start, waiting) = before {
            hub.starts(start);
            for (command, answer) in waiting {
                match answer {
                    Some(answer) => hub.asked(Asked { command, answer }),
                    None => hub.command(command),
                }
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, Stage> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
