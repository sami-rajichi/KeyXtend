//! The shared part of the watch with a scripted desk and a clock the test moves: which box is told, what a miss tells and
//! when it is made good, and the order of the looks.

use super::super::script::{Desk, Heard, Script, change, hearing, other, own, silent};
use super::*;
use kx_module_api::Mono;
use kx_module_api::ports::FieldError;
use kx_platform_fake::FakeClock;
use std::sync::mpsc::{self, Receiver};

mod heard;
mod missed;
mod order;

/// The waits before the looks these tests' watches make by themselves.
const GAPS: [Duration; 2] = [Duration::from_millis(10), Duration::from_millis(40)];

/// A watch's shared part, what its `tell` heard, its clock, and its thread's inbox.
struct Rig {
    shared: Shared,
    heard: Heard,
    clock: FakeClock,
    inbox: Receiver<Job>,
}

impl Rig {
    fn new() -> Self {
        let (tell, heard) = hearing();
        let (jobs, inbox) = mpsc::channel();
        let clock = FakeClock::new(Mono::default());
        let shared = Shared::new(tell, jobs, Arc::new(clock.clone()), &GAPS);
        Self {
            shared,
            heard,
            clock,
            inbox,
        }
    }

    /// A watch that was told `el`, the element in front of `desk`.
    fn told(desk: &Desk) -> Self {
        let rig = Self::new();
        rig.shared.look(desk);
        rig
    }

    /// What was told so far, oldest first.
    fn heard(&self) -> Vec<FieldChange> {
        lock(&self.heard).clone()
    }

    /// What the watch's thread does once its wait for the next look is over; false when no look is due by itself.
    fn waited(&self, desk: &Desk) -> bool {
        let Some(wait) = self.shared.wait() else {
            return false;
        };
        self.clock.advance(wait);
        self.shared.again(desk);
        true
    }
}
