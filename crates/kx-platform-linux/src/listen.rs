//! What the threads that follow the session bus share (P15): their start, bounded by a wait; the next message of one
//! stream or of two; and the connection such a thread joins, which its owner closes once.

use crate::x11::lock;
use futures_core::Stream;
use std::future::poll_fn;
use std::pin::Pin;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::thread;
use std::time::Duration;
use zbus::{Connection, Message, MessageStream};

/// Where a worker thread says, once, whether it started.
pub(crate) type Told<E> = SyncSender<Result<(), E>>;

/// Starts `work` on a thread named `name` with a hold of its own and waits `wait` at most for its word. A late,
/// failed or unstarted thread gives `lost` or its error, and its hold closes, so a connection it joins later closes too.
pub(crate) fn start<E, W>(name: &str, wait: Duration, lost: E, work: W) -> Result<Arc<Hold>, E>
where
    E: Send + 'static,
    W: FnOnce(&Hold, &Told<E>) + Send + 'static,
{
    let hold = Arc::new(Hold::default());
    let kept = Arc::clone(&hold);
    let ready = spawn(name, move |told| work(&kept, &told));
    let answer = ready.and_then(|r| r.recv_timeout(wait).ok());
    match answer.unwrap_or(Err(lost)) {
        Ok(()) => Ok(hold),
        Err(e) => {
            hold.close();
            Err(e)
        }
    }
}

/// Runs `work` on a thread named `name` and waits `wait` at most for its answer; `None` when it is late or no thread
/// starts, so a hung bus never holds the caller.
pub(crate) fn within<T, W>(name: &str, wait: Duration, work: W) -> Option<T>
where
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
{
    let ready = spawn(name, move |told| {
        // The caller gave up when the send fails; the answer is then dropped.
        let _ = told.send(work());
    })?;
    ready.recv_timeout(wait).ok()
}

/// Runs `work` on a thread named `name` with a one-message channel back; `None` when no thread starts.
fn spawn<T, W>(name: &str, work: W) -> Option<Receiver<T>>
where
    T: Send + 'static,
    W: FnOnce(SyncSender<T>) + Send + 'static,
{
    let (told, ready) = mpsc::sync_channel(1);
    let started = thread::Builder::new()
        .name(name.into())
        .spawn(move || work(told));
    started.ok().map(|_| ready)
}

/// The next message `stream` yields, skipping any it could not read; `None` once its connection closed.
pub(crate) async fn next(stream: &mut MessageStream) -> Option<Message> {
    loop {
        if let Ok(msg) = poll_fn(|cx| Pin::new(&mut *stream).poll_next(cx)).await? {
            return Some(msg);
        }
    }
}

/// The next message of either stream, `a`'s first when both have one; `None` once their connection closed.
pub(crate) async fn either(a: &mut MessageStream, b: &mut MessageStream) -> Option<Message> {
    loop {
        let got = poll_fn(|cx| match Pin::new(&mut *a).poll_next(cx) {
            Poll::Ready(m) => Poll::Ready(m),
            Poll::Pending => Pin::new(&mut *b).poll_next(cx),
        })
        .await?;
        if let Ok(msg) = got {
            return Some(msg);
        }
    }
}

/// Where a worker thread's connection stands.
#[derive(Default)]
enum Held {
    /// Not joined yet.
    #[default]
    Waiting,
    /// Joined, for the owner to use and close.
    Joined(Connection),
    /// The owner let go.
    Gone,
}

/// The connection a worker thread joins and its owner closes, once; a close before the join closes it as it comes.
#[derive(Default)]
pub(crate) struct Hold(Mutex<Held>);

impl Hold {
    /// Keeps `conn` for the owner; false when the owner already let go, so the thread closes it and ends.
    pub(crate) fn keep(&self, conn: &Connection) -> bool {
        let mut held = lock(&self.0);
        if matches!(*held, Held::Gone) {
            return false;
        }
        *held = Held::Joined(conn.clone());
        true
    }

    /// The kept connection, while there is one.
    pub(crate) fn conn(&self) -> Option<Connection> {
        match &*lock(&self.0) {
            Held::Joined(conn) => Some(conn.clone()),
            Held::Waiting | Held::Gone => None,
        }
    }

    /// Lets go: the kept connection closes now, ending its thread's streams, and one joined later closes as it comes.
    pub(crate) fn close(&self) {
        let held = std::mem::replace(&mut *lock(&self.0), Held::Gone);
        if let Held::Joined(conn) = held {
            // A close that fails finds the socket already gone, which is the end sought.
            let _ = zbus::block_on(conn.close());
        }
    }
}

#[cfg(test)]
mod tests;
