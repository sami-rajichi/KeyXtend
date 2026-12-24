//! Has the modules start again on the lists of a new pose: each reads what it keeps only as it starts.

use super::made::Made;
use super::pose::{Pose, held};
use super::seeds;
use super::swap::Swap;
use kx_crypto::{MemoryShelf, MemoryStore};
use kx_module_api::ModuleId;
use kx_module_api::ports::LocalTime;
use kx_ui::Request;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::{io, thread};

/// The forwarding thread's name, as a debugger shows it.
const THREAD: &str = "gate-requests";
/// How often a start is looked for, and how many times at most.
const EVERY: Duration = Duration::from_millis(20);
const LOOKS: u32 = 400;

/// Asks the kernel's thread as the UI does, until the UI's own requests end.
#[derive(Clone)]
pub struct Asker(Arc<Mutex<Option<Sender<Request>>>>);

impl Asker {
    /// It beside the UI's `requests`: the queue that holds both.
    ///
    /// # Errors
    /// When the thread does not start.
    pub fn beside(requests: Receiver<Request>) -> io::Result<(Self, Receiver<Request>)> {
        let (tx, both) = mpsc::channel();
        let own = Self(Arc::new(Mutex::new(Some(tx.clone()))));
        let ends = own.clone();
        let through = move || {
            // An end on either side ends both, as the kernel's thread stops only once nobody can ask it.
            let _ = requests.iter().try_for_each(|r| tx.send(r));
            held(&ends.0).take();
        };
        let thread = thread::Builder::new().name(THREAD.into());
        thread.spawn(through)?;
        Ok((own, both))
    }

    /// Asks for `module` to stop and start again.
    fn again(&self, module: ModuleId) {
        if let Some(tx) = held(&self.0).as_ref() {
            for on in [false, true] {
                let _ = tx.send(Request::SetEnabled { module, on });
            }
        }
    }
}

/// The lists that the modules find.
#[derive(Clone)]
pub struct Lists {
    /// The clipboard history's.
    pub copies: Arc<Swap<MemoryShelf>>,
    /// Quick-fill's.
    pub notes: Arc<Swap<MemoryStore>>,
    /// What they hold.
    made: Arc<Mutex<Made>>,
}

/// Both lists with what `made` tells at `now`; an entry that does not read leaves its list empty.
fn laid(made: &Made, now: &LocalTime) -> (Arc<MemoryShelf>, Arc<MemoryStore>) {
    let copies = seeds::copies(made, now).unwrap_or_else(|error| {
        tracing::warn!(%error, "the made-up copies were not laid");
        super::swap::shelf()
    });
    let notes = seeds::notes(made, now).unwrap_or_else(|why| {
        tracing::warn!("{why}");
        MemoryStore::new()
    });
    (Arc::new(copies), Arc::new(notes))
}

impl Lists {
    /// The lists as `made` tells them at `now`.
    pub fn of(made: Made, now: &LocalTime) -> Self {
        let (copies, notes) = laid(&made, now);
        Self {
            copies: Arc::new(Swap::new(copies)),
            notes: Arc::new(Swap::new(notes)),
            made: Arc::new(Mutex::new(made)),
        }
    }

    /// Has each module whose list `pose` changes start again on it through `asker`, and waits until it did.
    pub fn turn(&self, pose: &Pose, now: &LocalTime, asker: &Asker) {
        let was = std::mem::replace(&mut *held(&self.made), pose.made.clone());
        let (copies, notes) = laid(&pose.made, now);
        if !was.same_copies(&pose.made) {
            self.copies.fill(copies);
            asker.again(kx_mod_clipboard::ID);
            wait(|| self.copies.found());
        }
        if !was.same_notes(&pose.made) {
            self.notes.fill(notes);
            asker.again(kx_mod_vault::ID);
            wait(|| self.notes.found());
        }
    }
}

/// Waits until the module `found` its list; past the longest wait it only says so, as the picture tool then finds nothing.
fn wait(found: impl Fn() -> bool) {
    let came = (0..LOOKS).any(|_| {
        let there = found();
        if !there {
            thread::sleep(EVERY);
        }
        there
    });
    if !came {
        tracing::warn!("a module did not start again on the made-up list");
    }
}
