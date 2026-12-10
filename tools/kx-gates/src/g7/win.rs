//! G7's Settings window on the running copy: opened by a real click on the keyboard's Settings key, closed by Settings'
//! Look route, its parts found by their UI Automation ids, and typed in with the keyboard's keys while it is in front.

use kx_mod_keyboard::{Latch, Modifiers, Role};
use kx_module_api::ports::LayoutId;
use kx_module_api::{Redacted, is_rtl};
use kx_platform_windows::uia::{self, Uia};
use kx_platform_windows::{WinLayouts, front, layouts, screen};
use serde_json::{Value, json};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_END, VK_HOME, VK_LEFT, VK_RIGHT,
};

use super::ink::Grid;
use super::shift::{self, Shift};
use super::spell::{self, Mods};
use super::{Settings, places};
use crate::apps::Ctx;
use crate::clippanel::has_area;
use crate::g8lang::WinTarget;
use crate::keymap::Reader;
use crate::p13cfg::{G7, Move};
use crate::product::{self, Keyboard};
use crate::setlook::{Look, Route};
use crate::simuser::in_front;
use crate::win::{self, sleep_ms};
use crate::{board, capture, keys, keystate, shot, walk};

/// Why G7 reads no ink when the keyboard lies over the field.
const COVERED: &str =
    "the keyboard covers Settings' field, so G7 cannot see it: move Settings off the keyboard";

/// A caret key's virtual key (adapter table).
fn vk(m: Move) -> VIRTUAL_KEY {
    match m {
        Move::Home => VK_HOME,
        Move::End => VK_END,
        Move::Left => VK_LEFT,
        Move::Right => VK_RIGHT,
    }
}

/// Runs `g7 keyxtend` on the running copy: both layouts are found before anything changes.
pub fn run(ctx: &Ctx, _: &str) -> Result<Value, String> {
    let g = &ctx.cfg.g7;
    let layout = |lang: &str| {
        let none = || format!("no {lang} layout is installed, so G7 changed nothing");
        capture::find(&WinLayouts, lang).ok_or_else(none)
    };
    let ids = [layout(&g.base)?, layout(&g.lang)?];
    let reader = Reader::new()?;
    let s = WinSettings::new(ctx, &reader)?;
    let mut v = super::gate(&WinTarget::of(ctx), &s, g, ids)?;
    v["keyboard"] = json!(product::NAME);
    Ok(v)
}

/// The Settings window on the running copy.
struct WinSettings<'a> {
    ctx: &'a Ctx<'a>,
    reader: &'a Reader,
    route: Route<'a>,
    uia: Uia,
    /// The keyboard's key that opens Settings, by board id.
    opener: String,
}

impl<'a> WinSettings<'a> {
    /// Settings on the running copy, read with `reader`.
    fn new(ctx: &'a Ctx<'a>, reader: &'a Reader) -> Result<Self, String> {
        Ok(Self {
            ctx,
            reader,
            route: Route::new(ctx, reader)?,
            uia: Uia::new().map_err(|e| e.to_string())?,
            opener: board::id_of(Role::Settings)?,
        })
    }

    /// The `[g7]` settings.
    fn g(&self) -> &G7 {
        &self.ctx.cfg.g7
    }

    /// What `found` gives within `wait` ms, or none.
    fn within<T>(&self, wait: u64, found: impl FnMut() -> Option<T>) -> Option<T> {
        win::poll_until(wait, self.ctx.cfg.timing.poll_ms, found)
    }

    /// What `found` gives within `[g7] wait_ms`, or `why` with that wait.
    fn until<T>(&self, found: impl FnMut() -> Option<T>, why: &str) -> Result<T, String> {
        let wait = self.g().wait_ms;
        self.within(wait, found)
            .ok_or_else(|| format!("{why} within {wait} ms"))
    }

    /// The clicks that type `word` in `layout`, which Settings `w` types in, as the keyboard is set now.
    fn spelled(w: HWND, word: &str, shift: &str, layout: LayoutId) -> Result<Vec<String>, String> {
        let mods = Mods {
            caps: keystate::caps_on(w)?,
            stay: product::keyboard()?.modifiers == Modifiers::Stay,
        };
        let keys = walk::key_chars(layout)?.into_iter();
        let keys: Vec<_> = keys.map(|((_, id), c)| (id, c)).collect();
        spell::clicks(&keys, word, shift, mods)
    }

    /// Clicks each of `clicks` on keyboard `kb` while Settings `w` is in front, resting `[g7] key_ms` after each.
    fn click_all(&self, kb: &Keyboard, w: HWND, clicks: &[String]) -> Result<(), String> {
        clicks.iter().try_for_each(|id| {
            in_front(w)?;
            kb.click(id)?;
            sleep_ms(self.g().key_ms);
            Ok(())
        })
    }
}

/// The keyboard's Shift key, read and let go by UI Automation.
struct KbShift<'a> {
    reader: &'a Reader,
    hwnd: HWND,
    id: &'a str,
}

impl Shift for KbShift<'_> {
    fn latched(&self) -> Result<bool, String> {
        Ok(self.reader.toggled(self.hwnd, self.id)? == Some(true))
    }

    fn let_go(&self) -> Result<(), String> {
        self.reader.restore(self.hwnd, self.id)
    }
}

impl Settings for WinSettings<'_> {
    type Win = HWND;

    fn open(&self) -> Result<HWND, String> {
        // A real click: the copy then had the last input, so Windows lets Settings take the front.
        Keyboard::find()?.click(&self.opener)?;
        let mark = &self.ctx.cfg.settings_look.section;
        let shown = || product::shown().into_iter().find(|&w| self.shows(w, mark));
        self.until(shown, "Settings did not open")
    }

    fn close_late(&self) {
        self.route.close_late();
    }

    fn reads(&self, w: HWND, rtl: bool) -> Result<(), String> {
        let way = if rtl {
            "right to left"
        } else {
            "left to right"
        };
        let read = || (is_rtl(&win::title(w)) == rtl).then_some(());
        self.until(read, &format!("Settings did not read {way}"))
    }

    fn found(&self, w: HWND, id: &str) -> bool {
        let shows = || self.shows(w, id).then_some(());
        self.within(self.g().page_ms, shows).is_some()
    }

    fn press(&self, w: HWND, id: &str) -> Result<(), String> {
        self.wait(w, id, true)?;
        self.reader.invoke(w, id)
    }

    fn shows(&self, w: HWND, id: &str) -> bool {
        self.reader.rect(w, id).is_ok_and(|r| has_area(&r))
    }

    fn wait(&self, w: HWND, id: &str, shown: bool) -> Result<(), String> {
        let why = if shown { "did not show" } else { "did not go" };
        let done = || (self.shows(w, id) == shown).then_some(());
        self.until(done, &format!("{id} {why}"))
    }

    fn boxes(&self, w: HWND, ids: &[String]) -> Result<Vec<Option<RECT>>, String> {
        let at = win::rect(w)?;
        let found = |id: &String| self.reader.rect(w, id).ok().filter(has_area);
        Ok(ids
            .iter()
            .map(|id| found(id).map(|r| places::within(r, at)))
            .collect())
    }

    fn dpi(&self, w: HWND) -> u32 {
        screen::window_dpi(Some(w))
    }

    fn layout(&self, w: HWND) -> Option<LayoutId> {
        front::thread_layout(w).map(layouts::id)
    }

    fn type_word(
        &self,
        w: HWND,
        field: &str,
        word: &str,
        layout: LayoutId,
    ) -> Result<bool, String> {
        let (kb, id) = (Keyboard::find()?, board::latch_id(Latch::Shift)?);
        let clicks = Self::spelled(w, word, &id, layout)?;
        let latch = KbShift {
            reader: self.reader,
            hwnd: kb.hwnd,
            id: &id,
        };
        shift::around(&latch, || self.click_all(&kb, w, &clicks))?;
        let el = self.reader.find(w, field)?;
        let most = self.ctx.cfg.g1.max_read_chars;
        // Read and compared, never shown: a field could hold more than the word.
        let holds = || {
            let text = uia::value(&el, most).map(Redacted::new);
            text.is_some_and(|t| t.expose() == word).then_some(())
        };
        Ok(self.until(holds, "").is_ok())
    }

    fn caret(&self, w: HWND, field: &str, key: Move) -> Result<usize, String> {
        in_front(w)?;
        keys::combo(&[vk(key).0])?;
        sleep_ms(self.g().key_ms);
        let el = self.reader.find(w, field)?;
        let tp = self
            .uia
            .text_of(&el)
            .ok_or("the field has no TextPattern")?;
        uia::caret(&tp, self.ctx.cfg.g1.max_read_chars).map_err(|e| e.to_string())
    }

    fn grab(&self, w: HWND, field: &str) -> Result<Grid, String> {
        in_front(w)?;
        let r = self.reader.rect(w, field)?;
        if win::meet(&r, &win::rect(Keyboard::find()?.hwnd)?) {
            return Err(COVERED.into());
        }
        // Kept in memory for the ink's columns, never saved or logged.
        let shot = shot::of_box(&r)?;
        let side = |n: i32| usize::try_from(n).unwrap_or_default();
        Grid::new(side(shot.width), side(shot.height), shot.bgra)
    }

    fn restore(&self, w: HWND, id: &str) -> Result<(), String> {
        self.reader.restore(w, id)
    }

    fn close(&self, w: HWND) -> Result<(), String> {
        self.route.close(w)
    }

    fn saved(&self) -> Result<Option<toml::Table>, String> {
        product::running_file()
    }
}
