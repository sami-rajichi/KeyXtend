//! Our sends as Windows lands them: the taken part of each batch, a gesture that slips in right after it, and our
//! hooks going in or out.

use kx_module_api::ports::PointerAct;

use super::super::super::fake::Call;
use super::super::{Ev, Fate};
use super::Sim;

impl Sim {
    /// Takes the host's OS calls: the taken part of each batch lands as Windows puts it, a slipped gesture lands after
    /// it, and the hooks go in or out.
    pub(super) fn collect(&mut self) {
        for call in self.rig.world.take() {
            match call {
                Call::Send(acts) => {
                    let (takes, len) = (self.rig.world.takes.get(), acts.len());
                    let took = takes.map_or(len, |n| n.min(len));
                    let fate = if took < len { Fate::Cut } else { Fate::Kept };
                    for (i, act) in acts.iter().enumerate() {
                        self.mark(*act, if i < took { fate } else { Fate::Lost });
                    }
                    let ours: Vec<_> = self.rig.world.ids.borrow_mut().drain(..took).collect();
                    let sent = ours.into_iter().enumerate().map(|(i, (act, id))| Ev {
                        act,
                        ours: true,
                        id,
                        unseen: false,
                        owed: owed(&acts, i),
                    });
                    self.land(sent.collect());
                    if let Some(g) = self.slip.take() {
                        self.gesture(g);
                    }
                }
                Call::Hook => self.hooked = true,
                Call::Unhook => self.hooked = false,
                Call::Arm(_) | Call::Wake => {}
            }
        }
        self.grew |= self.rig.host.room() != self.room;
    }

    /// Puts our taken `sent` where Windows does. `SendInput` returns only once its input passed, so with our hooks out,
    /// or heard inside the send, it reaches the apps at once, after our own input still waiting and before the hand's;
    /// else it joins the stream.
    fn land(&mut self, sent: Vec<Ev>) {
        if !self.hooked && !sent.is_empty() {
            let (ours, hand) = self.stream.drain(..).partition(|ev| ev.ours);
            self.stream = hand;
            self.apps.extend(ours);
        }
        if !self.hooked || self.rig.world.inside.get() {
            self.apps.extend(sent);
        } else {
            self.stream.extend(sent);
        }
    }
}

/// True when act `i` of the batch `acts` is an Up we owed that looks like a release still to come in it: owed Ups go
/// first, all at the hand's newest point.
fn owed(acts: &[PointerAct], i: usize) -> bool {
    let ups = acts.iter().take_while(|a| matches!(a, PointerAct::Up(..)));
    i < ups.count() && acts.iter().skip(i + 1).any(|a| *a == acts[i])
}
