//! What comes up by itself beside the keyboard or a text: the places beside a panel's button, the room in its rows, and
//! what has no ids: the answers on the banner and the rows of the tray icon's menu.

use kx_module_api::ports::Rect;
use windows::Win32::UI::Accessibility::{
    UIA_ButtonControlTypeId, UIA_CONTROLTYPE_ID, UIA_MenuItemControlTypeId,
};

use super::{App, box_of};
use crate::shots::area;
use crate::shots::shown::{self, Host, Read, read};
use crate::shots::table::{By, Free, Spot};

impl App {
    /// The place beside a thing that `by` names, once that thing shows.
    pub(super) fn beside(&self, by: &By) -> Option<Rect> {
        let (thing, lie) = (self.find(&by.of)?, self.aside.lies.get(&by.lies)?);
        let mut windows = self.windows().into_iter();
        let panel = windows.find(|w| area::holds(*w, thing));
        Some(lie.beside(thing, panel.unwrap_or(thing), self.scale))
    }

    /// The room that the words of a row leave free, as the view that shows has them.
    pub(super) fn free(&self, free: &Free) -> Option<Rect> {
        let row = self.part(&free.of)?;
        self.view.get()?.free(free, &self.aside, row, self.scale)
    }

    /// Everything of the type `of` in the window of `host`, line by line and each from the left; none while that window
    /// does not show.
    #[allow(unsafe_code, reason = "A UI Automation call on our client.")]
    fn within(&self, host: Host, of: UIA_CONTROLTYPE_ID) -> Option<Vec<Read>> {
        let window = self.titled(host.title()?)?;
        // SAFETY: a plain call; a dead window gives an error.
        let root = unsafe { self.reader.auto().ElementFromHandle(window) }.ok()?;
        Some(read::sorted(self.named_in(&root, of)))
    }

    /// Row `n` of the menu of the tray's icon, with its words.
    pub(super) fn item(&self, n: usize) -> Option<Read> {
        let rows = self.within(Host::Menu, UIA_MenuItemControlTypeId)?;
        rows.into_iter().nth(n)
    }

    /// What only the measured view that shows knows the place of.
    pub(super) fn drawn(&self, spot: &Spot) -> Option<Rect> {
        let view = self.view.get()?;
        let [x, y, w, h] = view
            .part(&shown::name(spot)?)?
            .map(|v| area::whole(v * self.scale));
        let from = box_of(self.titled(view.on.title()?)?)?;
        Some(area::moved(area::rect(x, y, w, h), from.x, from.y))
    }

    /// The answers of the banner as one, or the one that turns it down, as `spot` asks, with its name.
    pub(super) fn answer(&self, spot: &Spot) -> Option<Read> {
        read::answer(self.within(Host::Notice, UIA_ButtonControlTypeId)?, spot)
    }
}
