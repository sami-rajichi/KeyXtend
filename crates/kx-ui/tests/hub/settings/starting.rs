//! Try again's "Starting…" (edge 16): it shows until the app answers, even an answer that comes before the click
//! returns; a Try again the app cannot take shows none, and a window opened again forgets one never answered.

use super::features::{modules, page, row, states};
use kx_module_api::ModuleId;
use kx_ui::settings_acts as acts;
use kx_ui::{FeatureRefused, Request};
use serde_json::json;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

/// How many Try agains the drain answers at once, so an answer racing the click is met.
const ROUNDS: usize = 200;
/// The longest the test waits for one answer or one request.
const WAIT: Duration = Duration::from_secs(10);

/// The module a switch or Try again asks for.
fn asked(request: &Request) -> ModuleId {
    match request {
        Request::SetEnabled { module, .. } | Request::Retry(module) => *module,
        other => panic!("not a feature's request: {other:?}"),
    }
}

/// The next request, read as soon as it is queued; `None` once the queue closes or after `WAIT`, so a failed test
/// leaves no thread spinning.
fn next(queue: &Receiver<Request>) -> Option<Request> {
    let end = Instant::now() + WAIT;
    while Instant::now() < end {
        match queue.try_recv() {
            Ok(request) => return Some(request),
            Err(TryRecvError::Empty) => std::hint::spin_loop(),
            Err(TryRecvError::Disconnected) => return None,
        }
    }
    None
}

#[test]
fn try_again_answered_at_once_never_stays_starting() {
    let [_, _, kept, ..] = modules();
    let mut rig = page(&states());
    let queue = std::mem::replace(&mut rig.rig.requests, channel().1);
    let (hub, (done, answered)) = (Arc::clone(&rig.rig.hub), channel());
    let drain = std::thread::spawn(move || {
        for _ in 0..ROUNDS {
            let Some(request) = next(&queue) else { return };
            hub.settings_switched(asked(&request), Some(FeatureRefused::KeptOff));
            done.send(()).unwrap();
        }
    });
    for round in 0..ROUNDS {
        assert!(rig.act(acts::RETRY, kept.as_str(), "", 0), "round {round}");
        answered.recv_timeout(WAIT).unwrap();
        let r = row(&rig, kept);
        let shown = (&r["starting"], &r["retry"]);
        assert_eq!(shown, (&json!(false), &json!(true)), "round {round}");
    }
    drain.join().unwrap();
}

#[test]
fn a_try_again_the_app_cannot_take_shows_no_starting() {
    let [_, _, kept, ..] = modules();
    let mut rig = page(&states());
    drop(std::mem::replace(&mut rig.rig.requests, channel().1));
    assert!(
        !rig.act(acts::RETRY, kept.as_str(), "", 0),
        "nothing was asked"
    );
    let r = row(&rig, kept);
    assert_eq!((&r["starting"], &r["retry"]), (&json!(false), &json!(true)));
}

#[test]
fn a_window_opened_again_forgets_a_try_again_never_answered() {
    let [_, _, kept, ..] = modules();
    let rig = page(&states());
    assert!(rig.act(acts::RETRY, kept.as_str(), "", 0));
    assert_eq!(row(&rig, kept)["starting"], true);
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    let r = row(&rig, kept);
    assert_eq!((&r["starting"], &r["retry"]), (&json!(false), &json!(true)));
}
