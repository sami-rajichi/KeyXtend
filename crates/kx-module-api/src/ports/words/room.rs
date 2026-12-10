//! The chip lane's freed room: each top-bar part the user hides beside the lane lets one more chip show,
//! up to the top of `[predict] chips`' range. The ui tells the count; prediction adds it.

use super::GATE;
use crate::{Capability, Event};

/// The setting of the Word prediction section that counts the lane's chips, which the Keyboard parts page adds its
/// freed room to.
pub const CHIPS_KEY: &str = "chips";

/// From the ui: how many chips the lane may show past `[predict] chips`, one per top-bar part hidden beside it. The ui
/// sends it as it starts, at each change and when asked.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ChipRoom {
    /// The chips freed.
    pub extra: u8,
}

impl Event for ChipRoom {
    const NAME: &'static str = "chip-room";
    const CAPABILITY: Option<Capability> = GATE;
}

/// To the ui: send `ChipRoom` again, for a prediction module that starts after the ui.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChipRoomAsk;

impl Event for ChipRoomAsk {
    const NAME: &'static str = "chip-room-ask";
    const CAPABILITY: Option<Capability> = GATE;
}

/// The most chips a lane shows: `chips` and the `extra` freed, never past `top`, the top of `chips`' range.
#[must_use]
pub fn lane_room(chips: u8, extra: u8, top: u8) -> u8 {
    chips.saturating_add(extra).min(top)
}
