//! The host on the hook's thread (ADR-0027, ADR-0100): the engine decides each move and press of a grabbed device's
//! frame, what it lets pass goes on through the device's copy behind its acts, what follows a press it makes waits a
//! moment, and after a panic everything passes. It is generic over `Desk`, so a fake drives it in tests.

use super::Table;
use super::acts::{act, passed, report};
use super::frame::{Raw, Seen, seen};
use super::held::Held;
use super::later::{Later, Out};
use super::place::{Place, Scale};
use super::stats::Stats;
use kx_module_api::Mono;
use kx_module_api::ports::{
    Button, HookError, Point, PointerAct, PointerEngine, PointerEvent, Scan,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

/// The system's side of the host: the clock, the X server's word at a press, and the copies.
pub(super) trait Desk {
    /// The platform clock.
    fn now(&self) -> Mono;

    /// What the X server tells of the pointer as a button goes down or up.
    fn look(&self) -> Look;

    /// Sends `raws` on the copy of device `dev`; false when the kernel refused them.
    fn send(&mut self, dev: u64, raws: &[Raw]) -> bool;
}

/// The X server's word: the window under the pointer is ours, its screen's DPI, and the pointer's place when it knows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Look {
    pub ours: bool,
    pub dpi: u32,
    pub at: Option<Point>,
}

/// The grabbed device a frame came from: its id in the run, and its axes' scale when it is a tablet.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Dev {
    pub id: u64,
    pub scale: Option<Scale>,
}

/// The hook's state: the engine and its lent buffer, the pointer as followed, and the numbers.
pub(super) struct Host<D: Desk> {
    pub desk: D,
    t: &'static Table,
    /// A key's evdev code.
    keys: fn(Scan) -> Option<u16>,
    /// Gone after a panic; everything passes then.
    engine: Option<Box<dyn PointerEngine>>,
    /// Lent to every engine call; reserved once with its `max_acts`, so pushes never allocate.
    lent: Vec<PointerAct>,
    place: Place,
    /// The device heard last, through which a settle's acts go.
    last: Option<Dev>,
    /// Where a release goes: the copy that holds what it lets go.
    held: Held,
    /// Every write, in order, held back after a press the engine makes.
    later: Later,
    stats: Arc<Stats>,
}

impl<D: Desk> Host<D> {
    /// A host for `engine` with the pointer at `at`.
    pub(super) fn new(
        desk: D,
        t: &'static Table,
        keys: fn(Scan) -> Option<u16>,
        engine: Box<dyn PointerEngine>,
        at: Point,
        stats: Arc<Stats>,
    ) -> Self {
        let lent = Vec::with_capacity(engine.max_acts());
        Self {
            desk,
            t,
            keys,
            engine: Some(engine),
            lent,
            place: Place::at(at),
            last: None,
            held: Held::default(),
            later: Later::new(Duration::from_millis(t.hook.press_gap_ms)),
            stats,
        }
    }

    /// Hears one frame of `dev`: each move and press goes to the engine, and what passes goes on behind its acts.
    pub(super) fn frame(&mut self, dev: Dev, frame: &[Raw]) {
        self.last = Some(dev);
        let mut pass = Vec::with_capacity(frame.len() + 1);
        let mut moved = false;
        for item in seen(self.t, frame) {
            let event = self.event(dev, item, moved);
            moved |= matches!(event, Some(PointerEvent::Move { .. }));
            if event.is_some_and(|e| self.decide(dev, e, &mut pass)) {
                continue;
            }
            passed(self.t, item, &mut pass);
            if matches!(event, Some(PointerEvent::Move { .. })) {
                self.place.shown();
            }
        }
        self.flush(dev, &mut pass);
    }

    /// Sends the writes whose gap ended, lets the engine settle when woken, when its deadline passed or while it has
    /// notes, and sends what it pushed through the last device.
    pub(super) fn turn(&mut self, woken: bool) {
        self.pump();
        let now = self.desk.now();
        let Some(engine) = self.engine.as_mut() else {
            return;
        };
        let lent = &mut self.lent;
        let settle = || {
            let due = engine.deadline().is_some_and(|d| d <= now);
            if woken || due || engine.has_notes() {
                engine.settle(now, lent);
            }
        };
        if catch_unwind(AssertUnwindSafe(settle)).is_err() {
            self.broke();
            return;
        }
        self.send_lent();
    }

    /// When `turn` is due next: the engine's deadline or the end of a gap with writes owed; `None` when neither is.
    pub(super) fn deadline(&mut self) -> Option<Mono> {
        let owed = self.later.due();
        let engine = self.engine_due();
        engine.into_iter().chain(owed).min()
    }

    /// The engine's deadline; `None` when it has none, or after a panic.
    fn engine_due(&mut self) -> Option<Mono> {
        let engine = self.engine.as_ref()?;
        let due = catch_unwind(AssertUnwindSafe(|| engine.deadline()));
        due.unwrap_or_else(|_| {
            self.broke();
            None
        })
    }

    /// Lets go of everything the engine holds and gives it up, as the run stops; every write owed goes first.
    pub(super) fn stop(&mut self) {
        self.release();
        self.give_up();
        for out in self.later.all() {
            self.write(&out);
        }
    }

    /// Forgets the device `id`, pulled out with its copy.
    pub(super) fn gone(&mut self, id: u64) {
        self.held.forget(id);
    }

    /// What the engine hears of `item`; none for what passes untouched. A press takes the X server's place of the
    /// pointer unless moves it cannot know yet came first: in this frame, or still waiting the gap.
    fn event(&mut self, dev: Dev, item: Seen, moved: bool) -> Option<PointerEvent> {
        let at = match item {
            Seen::Moved { dx, dy } => self.place.moved(dx, dy),
            Seen::Placed { x, y } => self.place.placed(dev.scale.as_ref(), x, y),
            Seen::Button { button, down, .. } => {
                let unseen = moved || self.later.due().is_some();
                return Some(self.press(button, down, unseen));
            }
            Seen::Other(_) => return None,
        };
        Some(PointerEvent::Move { at })
    }

    /// `button` going down or up where the hand is; the X server's place counts unless it is `unseen`.
    fn press(&mut self, button: Button, down: bool, unseen: bool) -> PointerEvent {
        let look = self.desk.look();
        if let Some(p) = look.at.filter(|_| !unseen) {
            self.place.sync(p);
        }
        let (at, ours) = (self.place.hand(), look.ours);
        if down {
            PointerEvent::Down {
                button,
                at,
                ours,
                dpi: look.dpi,
            }
        } else {
            PointerEvent::Up { button, at, ours }
        }
    }

    /// Gives `event` to the engine and sends its acts behind what passed before; true when it drops the event.
    fn decide(&mut self, dev: Dev, event: PointerEvent, pass: &mut Vec<Raw>) -> bool {
        let t0 = self.desk.now();
        let Some(engine) = self.engine.as_mut() else {
            return false;
        };
        let lent = &mut self.lent;
        let got = catch_unwind(AssertUnwindSafe(|| engine.on(event, t0, lent)));
        let us = self.desk.now().as_us().saturating_sub(t0.as_us());
        self.stats.timed(us);
        let Ok(dropped) = got else {
            self.flush(dev, pass);
            self.broke();
            return false;
        };
        if !self.lent.is_empty() {
            self.flush(dev, pass);
            self.send_lent();
        }
        dropped
    }

    /// Sends the lent acts through the last device, and empties them: one write up to each press, so every press
    /// starts its own gap.
    fn send_lent(&mut self) {
        let Some(dev) = self.last else {
            self.lent.clear();
            return;
        };
        let (t, keys, place) = (self.t, self.keys, &mut self.place);
        let mut outs = vec![(Vec::new(), false)];
        for a in self.lent.drain(..) {
            let raws = act(t, place, dev.scale.as_ref(), keys, a);
            let down = matches!(a, PointerAct::Down(..));
            if let Some((now, press)) = outs.last_mut() {
                now.extend(raws);
                *press = down;
            }
            if down {
                outs.push((Vec::new(), false));
            }
        }
        for (raws, press) in outs {
            self.send(dev, raws, press);
        }
    }

    /// Sends what passed, ended with a report, and empties it.
    fn flush(&mut self, dev: Dev, pass: &mut Vec<Raw>) {
        if !pass.is_empty() {
            pass.push(report(self.t));
            self.send(dev, std::mem::take(pass), false);
        }
    }

    /// Owes `raws` of `dev`, each release on the copy that holds it, and sends what may go now; they end with a press
    /// the engine made when `press`.
    fn send(&mut self, dev: Dev, raws: Vec<Raw>, press: bool) {
        let outs = self.held.route(self.t, dev.id, raws);
        let last = outs.len().saturating_sub(1);
        for (i, (dev, raws)) in outs.into_iter().enumerate() {
            let press = press && i == last;
            self.later.put(Out { dev, raws, press });
        }
        self.pump();
    }

    /// Sends the writes owed that may go now.
    fn pump(&mut self) {
        let now = self.desk.now();
        for out in self.later.take(now) {
            self.write(&out);
        }
    }

    /// Writes `out` on its copy, counting a refusal.
    fn write(&mut self, out: &Out) {
        if !self.desk.send(out.dev, &out.raws) {
            self.stats.send_failed();
        }
    }

    /// The engine panicked: it lets go once, then the host gives it up and everything passes.
    fn broke(&mut self) {
        self.lent.clear();
        self.release();
        self.give_up();
    }

    /// Sends the engine's let-go; a release that panics sends nothing.
    fn release(&mut self) {
        let Some(engine) = self.engine.as_mut() else {
            return;
        };
        let lent = &mut self.lent;
        match catch_unwind(AssertUnwindSafe(|| engine.release(lent))) {
            Ok(()) => self.send_lent(),
            Err(_) => self.lent.clear(),
        }
    }

    /// Drops the engine, whose `Drop` tells the module; a panic there is kept here.
    fn give_up(&mut self) {
        let engine = self.engine.take();
        let _ = catch_unwind(AssertUnwindSafe(move || drop(engine)));
    }
}

/// Why a start grabbed no mouse: the setup is due while the system refused, the system refused, or none is there.
pub(super) const fn refusal(t: &Table, denied: bool, setup_due: bool) -> HookError {
    match (denied, setup_due) {
        (true, true) => HookError::Setup,
        (true, false) => HookError::Refused(t.refused.denied),
        (false, _) => HookError::Refused(t.refused.none),
    }
}

/// True when what was read at `at` is `every` µs old by `now`, or was never read.
pub(super) fn stale(at: Option<Mono>, now: Mono, every: u64) -> bool {
    at.is_none_or(|a| now.as_us().saturating_sub(a.as_us()) >= every)
}

/// True when the batch the thread began at `since` µs plus one has run past `limit` µs by `now`; 0 means it waits.
pub(super) const fn stalled(since: u64, now: u64, limit: u64) -> bool {
    since > 0 && now.saturating_add(1).saturating_sub(since) > limit
}

#[cfg(test)]
mod tests;
