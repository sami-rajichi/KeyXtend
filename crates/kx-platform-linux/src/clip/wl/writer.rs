//! The writer over Wayland's data control (ADR-0098): its own connection and thread (`kx-clip-wl-owner`) set our copy
//! and fill each pipe another app asks for, as long as the writer lives, as the compositor keeps no copy of its own.

use super::super::offer::{Offered, offer};
use super::super::writer::token;
use super::super::{TABLE, Table};
use super::link::{Link, State};
use super::pipe::fill;
use crate::x11::lock;
use kx_module_api::ports::{ClipError, ClipPart, ClipWait, ClipboardWriter};
use kx_platform::clip::Write;
use std::io::{ErrorKind, Read, Write as _};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use wayland_client::Proxy;
use wayland_protocols::ext::data_control::v1::client::ext_data_control_source_v1::ExtDataControlSourceV1 as Source;

/// The answering thread's name.
const THREAD: &str = "kx-clip-wl-owner";
/// How many rings one read takes; any count works, as the rest wait for the next.
const RINGS: usize = 16;

/// One write: what to offer, who gets to it first, and where to say whether the compositor took it.
struct Job {
    all: Vec<Offered>,
    claim: Claim,
    done: SyncSender<bool>,
}

/// Won once: by the thread as it begins a write, or by the caller as it gives up, so a write given up never happens.
#[derive(Clone, Debug, Default)]
struct Claim(Arc<AtomicBool>);

impl Claim {
    /// True for the first to ask alone.
    fn won(&self) -> bool {
        !self.0.swap(true, Ordering::AcqRel)
    }
}

/// Our copy on the clipboard: its source and what it offers.
type Ours = (Source, Vec<Offered>);

/// Sets the clipboard through Wayland's data control; a write carries this run's token and asks to be left out of
/// histories, but a kept one.
#[derive(Default)]
pub struct WaylandClipboardWriter(Mutex<Option<Owner>>);

/// The thread that answers for our copy, made at the first write and again once its connection broke.
struct Owner {
    jobs: Sender<Job>,
    /// Rung once per job; dropping it ends the thread.
    wake: UnixStream,
    alive: Arc<AtomicBool>,
}

impl Owner {
    /// Connects and starts answering.
    fn start(t: &'static Table) -> Result<Self, ClipError> {
        let link = Link::open(t)?;
        let (wake, woken) = UnixStream::pair().map_err(|_| ClipError::Refused)?;
        woken
            .set_nonblocking(true)
            .map_err(|_| ClipError::Refused)?;
        let (jobs, inbox) = mpsc::channel();
        let alive = Arc::new(AtomicBool::new(true));
        let living = Arc::clone(&alive);
        let answer = move || {
            serve(link, &woken, &inbox, t.limits.reply());
            living.store(false, Ordering::Relaxed);
        };
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(answer)
            .map_err(|_| ClipError::Refused)?;
        Ok(Self { jobs, wake, alive })
    }

    /// Hands `all` to the thread and waits `wait` at most for it to begin, then as long for the compositor to take it.
    fn put(&self, all: Vec<Offered>, wait: Duration) -> Result<(), ClipError> {
        let (done, heard) = mpsc::sync_channel(1);
        let claim = Claim::default();
        let job = Job {
            all,
            claim: claim.clone(),
            done,
        };
        self.jobs.send(job).map_err(|_| ClipError::Refused)?;
        (&self.wake)
            .write_all(&[1])
            .map_err(|_| ClipError::Refused)?;
        let mut taken = heard.recv_timeout(wait);
        if taken.is_err() && !claim.won() {
            taken = heard.recv_timeout(wait);
        }
        match taken {
            Ok(true) => Ok(()),
            _ => Err(ClipError::Refused),
        }
    }
}

impl WaylandClipboardWriter {
    /// Sets the clipboard to `parts` with the marks of a `kind` write, on a new connection when the last broke.
    fn put(&self, parts: &[ClipPart], kind: Write) -> Result<(), ClipError> {
        let t: &'static Table = TABLE.as_ref().ok_or(ClipError::Refused)?;
        let all = offer(t, parts, kind, token()).ok_or(ClipError::Io)?;
        let mut kept = lock(&self.0);
        if kept
            .as_ref()
            .is_some_and(|o| !o.alive.load(Ordering::Relaxed))
        {
            *kept = None;
        }
        let owner = match kept.take() {
            Some(owner) => owner,
            None => Owner::start(t)?,
        };
        kept.insert(owner).put(all, t.limits.reply())
    }
}

impl ClipboardWriter for WaylandClipboardWriter {
    fn write(&self, parts: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Hidden)
    }

    fn write_lent(&self, parts: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Lent)
    }

    fn write_kept(&self, parts: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Kept)
    }
}

/// Sets each job's copy and fills what apps ask for, each pipe within `wait`, until the writer or the compositor goes.
fn serve(mut link: Link, woken: &UnixStream, jobs: &Receiver<Job>, wait: Duration) {
    let mut ours: Option<Ours> = None;
    while let Ok(rang) = link.wait(woken.as_fd()) {
        if link.state.gone || (rang && !rung(woken)) {
            break;
        }
        while let Ok(job) = jobs.try_recv() {
            if job.claim.won() {
                let _ = job.done.send(set(&mut link, &mut ours, job.all));
            }
        }
        answer(&mut link.state, ours.as_ref(), wait);
        let gone = ours
            .as_ref()
            .is_some_and(|(s, _)| link.state.cancelled.contains(&s.id()));
        link.state.cancelled.clear();
        if gone && let Some((source, _)) = ours.take() {
            source.destroy();
        }
    }
}

/// Reads every ring there is; false once the writer's end closed.
fn rung(mut woken: &UnixStream) -> bool {
    let mut rings = [0; RINGS];
    loop {
        match woken.read(&mut rings) {
            Ok(0) => return false,
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => return true,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
}

/// Offers `all` from a new source and makes it the clipboard, our last one destroyed; true once the compositor took it.
fn set(link: &mut Link, ours: &mut Option<Ours>, all: Vec<Offered>) -> bool {
    let (Some(source), Some(device)) = (link.source(), link.state.device.as_ref()) else {
        return false;
    };
    for (mime, _) in &all {
        source.offer(mime.clone());
    }
    device.set_selection(Some(&source));
    if let Some((old, _)) = ours.replace((source, all)) {
        old.destroy();
    }
    link.queue.roundtrip(&mut link.state).is_ok()
}

/// Fills each pipe asked of our copy now with its mime's bytes; a pipe for a source since replaced is closed unfilled.
fn answer(state: &mut State, ours: Option<&Ours>, wait: Duration) {
    for (source, mime, pipe) in state.asked.drain(..) {
        let bytes = ours
            .filter(|(s, _)| s.id() == source)
            .and_then(|(_, all)| all.iter().find(|(m, _)| *m == mime));
        if let Some((_, bytes)) = bytes {
            fill(&pipe, bytes, wait);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An owner whose thread never comes, the jobs it was handed, and the end its rings go to.
    fn stuck() -> (Owner, Receiver<Job>, UnixStream) {
        let (wake, woken) = UnixStream::pair().unwrap();
        let (jobs, inbox) = mpsc::channel();
        let alive = Arc::new(AtomicBool::new(true));
        (Owner { jobs, wake, alive }, inbox, woken)
    }

    #[test]
    fn a_write_the_caller_gave_up_is_never_begun() {
        let (owner, inbox, _woken) = stuck();
        let put = owner.put(Vec::new(), Duration::from_millis(1));
        assert_eq!(put, Err(ClipError::Refused));
        let job = inbox.try_recv().expect("the job still waits");
        assert!(!job.claim.won(), "the caller has it");
    }

    #[test]
    fn a_write_the_thread_begins_is_told_as_it_ends() {
        let (owner, inbox, _woken) = stuck();
        let thread = thread::spawn(move || {
            let job = inbox.recv().unwrap();
            assert!(job.claim.won());
            job.done.send(true).unwrap();
        });
        assert_eq!(owner.put(Vec::new(), Duration::from_secs(10)), Ok(()));
        thread.join().unwrap();
    }
}
