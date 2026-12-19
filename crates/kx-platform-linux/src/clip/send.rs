//! The large transfers of ours under way (ICCCM 2.7.2): each piece goes once the asker took the last, and an empty one
//! ends it. Pure, so tested everywhere.

use kx_module_api::Zeroizing;
use std::collections::VecDeque;

/// One transfer: the window and the property it goes through, its type, its bytes and how many went.
struct Send {
    place: (u32, u32),
    kind: u32,
    bytes: Zeroizing<Vec<u8>>,
    sent: usize,
}

/// The transfers under way, the oldest first.
#[derive(Default)]
pub(super) struct Sends(VecDeque<Send>);

/// A piece to put: its type and bytes; an empty one ends the transfer.
pub(super) type Piece<'a> = (u32, &'a [u8]);

impl Sends {
    /// Starts a transfer of `bytes` of type `kind` through `place`, in place of one there already; past `most` the
    /// oldest is dropped.
    pub(super) fn start(
        &mut self,
        place: (u32, u32),
        kind: u32,
        bytes: Zeroizing<Vec<u8>>,
        most: usize,
    ) {
        self.0.retain(|s| s.place != place);
        while self.0.len() >= most.max(1) {
            self.0.pop_front();
        }
        self.0.push_back(Send {
            place,
            kind,
            bytes,
            sent: 0,
        });
    }

    /// The next piece through `place`, of `size` bytes at most, as the asker took the last; `None` when none is under
    /// way there.
    pub(super) fn next(&mut self, place: (u32, u32), size: usize) -> Option<Piece<'_>> {
        let at = self.0.iter().position(|s| s.place == place)?;
        if self.0[at].sent == self.0[at].bytes.len() {
            return self.0.remove(at).map(|s| (s.kind, &[][..]));
        }
        let send = &mut self.0[at];
        let from = send.sent;
        send.sent = from.saturating_add(size.max(1)).min(send.bytes.len());
        Some((send.kind, &send.bytes[from..send.sent]))
    }

    /// True while one goes to window `win`.
    pub(super) fn to(&self, win: u32) -> bool {
        self.0.iter().any(|s| s.place.0 == win)
    }
}
