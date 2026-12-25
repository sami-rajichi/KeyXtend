//! The kernel's thread: it drains the UI's requests, from Try again and Settings' writes to a later copy's look at
//! whether this thread works, and tells the hub how each went. Quit ends the queue: it stops hearing later copies,
//! stops every module, then ends the UI, even when stopping panics.

use crate::copy::Session;
use crate::hidden::{Asked, Deletes};
use kx_kernel::{Kernel, KernelError};
use kx_module_api::ModuleId;
use kx_ui::{FeatureRefused, Hub, Request};
use std::io;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::thread::{self, JoinHandle};
use toml::Table;

/// The kernel thread's name, as debuggers show it.
const THREAD: &str = "kernel";

/// Runs `drain` on the kernel's own thread, which takes the kernel, the copies `asked` about and this copy's `session`.
///
/// # Errors
/// When the thread cannot start; the kernel then stops its modules as it drops.
pub fn spawn(
    kernel: Kernel,
    hub: Arc<Hub>,
    requests: Receiver<Request>,
    asked: Option<Asked>,
    session: Option<Session>,
) -> io::Result<JoinHandle<()>> {
    let run = move || drain(kernel, &hub, &requests, asked, session.as_ref());
    thread::Builder::new().name(THREAD.to_owned()).spawn(run)
}

/// Handles each request until the queue ends, which it does right after Quit; a delete a Yes started runs on until
/// `release`. With no copies `asked` about, an answer changes nothing; Quit first deafens this copy's `session`.
pub fn drain(
    mut kernel: Kernel,
    hub: &Hub,
    requests: &Receiver<Request>,
    mut asked: Option<Asked>,
    session: Option<&Session>,
) {
    while let Ok(request) = requests.recv() {
        match request {
            Request::Retry(module) => {
                let done = kernel.retry(module);
                if let Err(e) = &done {
                    tracing::warn!(module = %module, error = e.kind(), "try again was refused");
                }
                hub.settings_switched(module, refusal(done, FeatureRefused::Retry));
            }
            Request::Answered { notice, yes } => {
                if let Some(asked) = asked.as_mut() {
                    asked.answer(&mut kernel, &notice, yes);
                }
            }
            Request::SetValues { owner, values } => write(&mut kernel, hub, owner, values),
            Request::SetEnabled { module, on } => switch(&mut kernel, hub, module, on),
            Request::Alive => {
                hub.alive();
                continue;
            }
            Request::Quit => {
                let _end = EndUi(hub);
                if let Some(session) = session {
                    session.deafen();
                }
                kernel.stop_all();
                continue;
            }
        }
        hub.settings_drained();
    }
}

/// Writes `values` to `owner`'s settings and tells the hub whether the kernel took them; a refusal is logged by its
/// keys, never a value.
fn write(kernel: &mut Kernel, hub: &Hub, owner: ModuleId, values: Table) {
    let keys: Vec<String> = values.keys().cloned().collect();
    let taken = kernel.set_values(owner, values);
    if let Err(e) = &taken {
        tracing::warn!(module = %owner, ?keys, error = e.kind(), "a settings change was refused");
    }
    hub.settings_wrote(owner, taken.is_ok());
}

/// Switches `module` on or off and tells the hub how it went; a refusal is logged by its kind.
fn switch(kernel: &mut Kernel, hub: &Hub, module: ModuleId, on: bool) {
    let done = kernel.set_enabled(module, on);
    if let Err(e) = &done {
        tracing::warn!(module = %module, on, error = e.kind(), "a feature switch was refused");
    }
    hub.settings_switched(module, refusal(done, FeatureRefused::Switch));
}

/// The reason the feature's row names for a refused switch or Try again: a kept-off module says so, any other refusal
/// is `other`.
fn refusal(done: Result<(), KernelError>, other: FeatureRefused) -> Option<FeatureRefused> {
    done.err().map(|e| match e {
        KernelError::KeptOff(_) => FeatureRefused::KeptOff,
        _ => other,
    })
}

/// Ends the app's hold on the `session`, so a new launch starts normally, then waits for the `deletes` still running.
pub fn release(session: &Session, deletes: &Deletes) {
    session.free();
    deletes.settle();
}

/// Stops the app after Qt's loop: asks the kernel's thread to quit, unless it was asked already, removes the tray icon
/// and waits for the thread. False when the thread ended in a panic, which is logged.
pub fn stop(hub: &Hub, kernel: JoinHandle<()>) -> bool {
    let _ = hub.quit();
    hub.tray_hide();
    let joined = kernel.join().is_ok();
    if !joined {
        tracing::error!("the kernel's thread ended in a panic");
    }
    joined
}

/// Ends the UI when it drops, so Quit ends it even if stopping the modules panics.
struct EndUi<'a>(&'a Hub);

impl Drop for EndUi<'_> {
    fn drop(&mut self) {
        self.0.end_ui();
    }
}

#[cfg(test)]
mod tests;
