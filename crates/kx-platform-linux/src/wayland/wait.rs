//! The `kx-wayland` thread's bounded waits (P15, ADR-0075): a portal step that answers at once within the table's
//! time, and the system's dialog cut short once the last handle goes.

use async_io::{Async, Timer};
use std::future::{Future, pending, poll_fn};
use std::os::unix::net::UnixStream;
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

/// `fut`'s answer, or `None` once `end` comes first; `fut` is asked first.
async fn first<T>(fut: impl Future<Output = T>, end: impl Future) -> Option<T> {
    let (mut fut, mut end) = (pin!(fut), pin!(end));
    poll_fn(|cx| match fut.as_mut().poll(cx) {
        Poll::Ready(answer) => Poll::Ready(Some(answer)),
        Poll::Pending => end.as_mut().poll(cx).map(|_| None),
    })
    .await
}

/// `fut`'s answer, or `None` when it takes longer than `wait`.
pub(super) async fn within<T>(wait: Duration, fut: impl Future<Output = T>) -> Option<T> {
    first(fut, Timer::after(wait)).await
}

/// `fut`'s answer, or `None` once the other end of `stop` is closed.
pub(super) async fn unless_closed<T>(stop: &UnixStream, fut: impl Future<Output = T>) -> Option<T> {
    first(fut, closed(stop)).await
}

/// Comes once `stop` reads its other end closed; never when it cannot be watched.
async fn closed(stop: &UnixStream) {
    let Ok(watched) = Async::new(stop) else {
        return pending().await;
    };
    if watched.readable().await.is_err() {
        pending::<()>().await;
    }
}
