//! The Settings window's Look section on the running copy, by UI Automation and `[settings_look]`'s ids.

use kx_mod_keyboard::Role;
use windows::Win32::Foundation::HWND;

use super::{Look, Picked, route};
use crate::apps::Ctx;
use crate::clippanel::has_area;
use crate::keymap::Reader;
use crate::p13cfg::SettingsLook;
use crate::win::{self, sleep_ms};
use crate::{board, product, uilook};

/// The Settings window's Look section on the running copy.
pub struct Route<'a> {
    s: &'a SettingsLook,
    reader: &'a Reader,
    /// The keyboard's key that opens Settings, by board id.
    open: String,
    /// How often a wait looks again: `[timing] poll_ms`.
    poll_ms: u64,
    /// The rest after each pick: the running copy's `[ui] apply_ms` and `[settings_look] pick_ms`.
    rest_ms: u64,
}

impl<'a> Route<'a> {
    /// The route on the running copy, read with `reader`, whose write delay each pick waits out.
    pub fn new(ctx: &'a Ctx<'a>, reader: &'a Reader) -> Result<Self, String> {
        let s = &ctx.cfg.settings_look;
        Ok(Self {
            s,
            reader,
            open: board::id_of(Role::Settings)?,
            poll_ms: ctx.cfg.timing.poll_ms,
            rest_ms: uilook::running()?.apply_ms.saturating_add(s.pick_ms),
        })
    }

    /// Picks `cards` in Settings for `owner`, as `route` says; `opened` runs once Look shows its cards and `back` after
    /// Close.
    pub fn pick(
        &self,
        cards: &[String],
        owner: &str,
        opened: &mut dyn FnMut() -> Result<(), String>,
        back: &dyn Fn() -> Result<(), String>,
    ) -> Picked {
        route(self, cards, owner, opened, back)
    }

    /// True when window `w` shows a part with UI Automation id `id`.
    fn has(&self, w: HWND, id: &str) -> bool {
        self.reader.rect(w, id).is_ok_and(|r| has_area(&r))
    }

    /// What `found` gives within `[settings_look] wait_ms`, or `why` with that wait.
    fn until<T>(&self, found: impl FnMut() -> Option<T>, why: &str) -> Result<T, String> {
        let wait = self.s.wait_ms;
        win::poll_until(wait, self.poll_ms, found).ok_or_else(|| format!("{why} within {wait} ms"))
    }
}

impl Look for Route<'_> {
    type Win = HWND;

    fn open(&self) -> Result<HWND, String> {
        product::invoke(self.reader, &self.open)?;
        let shown = || {
            product::shown()
                .into_iter()
                .find(|&w| self.has(w, &self.s.section))
        };
        self.until(shown, "Settings did not open")
    }

    fn close_late(&self) {
        // A window that shows late still goes; with none, there is nothing to close.
        let _ = product::restore(self.reader, &self.s.close);
    }

    fn section(&self, w: HWND, first: &str) -> Result<(), String> {
        self.reader.invoke(w, &self.s.section)?;
        let card = self.s.card_id(first);
        self.until(
            || self.has(w, &card).then_some(()),
            "the Look section showed no theme cards",
        )
    }

    fn pick(&self, w: HWND, card: &str) -> Result<(), String> {
        self.reader.invoke(w, &self.s.card_id(card))?;
        sleep_ms(self.rest_ms);
        Ok(())
    }

    fn restore(&self, w: HWND, card: &str) -> Result<(), String> {
        self.reader.restore(w, &self.s.card_id(card))?;
        sleep_ms(self.rest_ms);
        Ok(())
    }

    fn close(&self, w: HWND) -> Result<(), String> {
        self.reader.restore(w, &self.s.close)?;
        let gone = || (!product::shown().contains(&w)).then_some(());
        self.until(gone, "Settings did not close")
    }

    fn theme(&self) -> Result<String, String> {
        uilook::running().map(|l| l.theme)
    }
}
