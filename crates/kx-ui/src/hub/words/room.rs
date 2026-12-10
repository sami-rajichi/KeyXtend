//! The chip lane's freed room: each top-bar part hidden beside the lane frees one word chip, which the ui
//! tells prediction as it starts, after each `[ui]` change and whenever prediction asks.

use crate::hub::Hub;
use crate::settings::freed;
use kx_module_api::ports::{ChipRoom, ChipRoomAsk};
use kx_module_api::{Bus, EventError, Subscription};
use std::sync::Arc;

impl Hub {
    /// Answers prediction's ask for the room on the limited handle `gated`.
    pub(in crate::hub) fn hear_room(
        self: &Arc<Self>,
        gated: &Bus,
    ) -> Result<Subscription, EventError> {
        gated.check::<ChipRoom>()?;
        self.hear(gated, |hub, _: &ChipRoomAsk| hub.tell_room())
    }

    /// Tells prediction the chips the hidden parts free now; prediction draws no new lane for the same room.
    pub(in crate::hub) fn tell_room(&self) {
        let extra = freed(&self.lock().settings.bar_hide);
        self.send(&ChipRoom { extra });
    }
}
