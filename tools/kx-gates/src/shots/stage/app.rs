//! The parts of the running test build: where each is, which keys are lit and which language it speaks, read through UI
//! Automation and its windows. Nothing here presses anything.

use std::cell::Cell;
use std::collections::BTreeSet;

use kx_mod_keyboard::Role;
use kx_module_api::ports::{Point, Rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    IUIAutomationElement, TreeScope_Descendants, UIA_ButtonControlTypeId, UIA_CONTROLTYPE_ID,
    UIA_CheckBoxControlTypeId, UIA_ControlTypePropertyId, UIA_RadioButtonControlTypeId,
    UIA_TextControlTypeId,
};

use crate::keymap::Reader;
use crate::product::{self, Keyboard};
use crate::shots::area;
use crate::shots::pointer::live;
use crate::shots::ring::Ring;
use crate::shots::shown::{Host, Read, View, read};
use crate::shots::table::{Aside, Side, Spot};
use crate::shots::window::{self, Window};
use crate::{board, ftl, win};

mod popped;

/// The title of the window that draws the ring and the badge, by its text's key, of those that draw a shadow, and of the
/// four edges of the scroll pad's frame.
const POINTER: &str = "window.pointer";
const SHADOW: &str = "window.shadow";
const OUTLINE: &str = "window.outline";
/// What names a key to a screen reader, before its board id.
const NAME: &str = "key.";
/// The key whose name differs in every language, so it says which one the keyboard speaks.
const TELLS: Role = Role::Caps;

/// The running test build.
pub struct App {
    /// Its process.
    pub pid: u32,
    keyboard: HWND,
    reader: Reader,
    ring: Ring,
    /// Pixels to a unit.
    pub scale: f64,
    /// Its Settings by its own numbers, where it opens.
    settings: Option<Window>,
    /// Where a mark lies that is no thing itself, and the measured view that shows.
    aside: Aside,
    view: Cell<Option<&'static View>>,
}

impl App {
    /// The test build that runs as `pid`, whose keyboard shows; `ring` and `scale` say where its badge lies when no
    /// reader does, `settings` where the key in a row does, which no reader hears, and `aside` what lies beside a thing.
    pub fn open(
        pid: u32,
        ring: Ring,
        (scale, settings): (f64, Option<Window>),
        aside: Aside,
    ) -> Result<Self, String> {
        let keyboard = Keyboard::find()?.hwnd;
        if win::owner(keyboard).0 != pid {
            return Err("the keyboard that shows is not the test build's".into());
        }
        Ok(Self {
            pid,
            keyboard,
            reader: Reader::new()?,
            ring,
            scale,
            settings,
            aside,
            view: Cell::new(None),
        })
    }

    /// The measured `view` shows from now on, by which the room beside a row's words is known.
    pub fn shows(&self, view: Option<&'static View>) {
        self.view.set(view);
    }

    /// The measured view that shows.
    pub fn view(&self) -> Option<&'static View> {
        self.view.get()
    }

    /// Where `spot`, one of its parts, is now; none while it does not show.
    pub fn find(&self, spot: &Spot) -> Option<Rect> {
        match spot {
            Spot::Id(id) | Spot::Part(id) => self.part(id),
            Spot::Button(nth) => self.buttons(&nth.of).into_iter().nth(nth.n),
            Spot::Buttons(id) => self.buttons(id).into_iter().reduce(area::union),
            Spot::Between(id) => {
                let all = self.buttons(id);
                Some(area::between(*all.first()?, *all.last()?))
            }
            Spot::All(ids) | Spot::Parts(ids) => {
                let all: Option<Vec<Rect>> = ids.iter().map(|id| self.part(id)).collect();
                all?.into_iter().reduce(area::union)
            }
            Spot::Act(id) => Some(self.settings.as_ref()?.act(self.part(id)?)),
            Spot::Choice(n) => self.shown(UIA_RadioButtonControlTypeId).into_iter().nth(*n),
            Spot::Tile(n) => self.tile(*n).map(|(at, _)| at),
            Spot::Tiles(count) => {
                let all = self.shown(UIA_CheckBoxControlTypeId);
                let first = all.get(..*count)?.iter().copied();
                first.reduce(area::union)
            }
            Spot::Foot(side) => self.foot(*side).map(|(at, _)| at),
            Spot::Grown(grown) => {
                let of = self.find(&grown.of)?;
                Some(grown.around(of, self.scale))
            }
            Spot::Half(half) => self.find(&half.of).map(|of| half.on(of)),
            Spot::By(by) => self.beside(by),
            Spot::Free(free) => self.free(free),
            Spot::Answers | Spot::Later => self.answer(spot).map(|(at, _)| at),
            Spot::Item(n) => self.item(*n).map(|(at, _)| at),
            Spot::Drawn(_) => self.drawn(spot),
            Spot::Either(ids) => ids.iter().find_map(|id| self.part(id)),
            Spot::Share(share) => self.part(&share.of).map(|key| share.on(key)),
            Spot::Window(key) => self.titled(key).and_then(box_of),
            Spot::Keyboard => box_of(self.keyboard),
            Spot::Badge => self.badge(),
            _ => None,
        }
    }

    /// The part with UI Automation id `id`, on the keyboard first, then in its other windows.
    fn part(&self, id: &str) -> Option<Rect> {
        let others = product::shown_by(self.pid);
        let all = [self.keyboard].into_iter().chain(others);
        let boxes = all.filter_map(|w| self.reader.rect(w, id).ok());
        boxes
            .map(|r| area::from_win(&r))
            .find(|r| r.w > 0 && r.h > 0)
    }

    /// Its shown window whose title is the text of `key` in any language.
    fn titled(&self, key: &str) -> Option<HWND> {
        let titles = ftl::every(key).ok()?;
        let mut shown = product::shown_by(self.pid).into_iter();
        shown.find(|&w| titles.contains(&win::title(w)))
    }

    /// The buttons in the part `id` of its other windows, from the left.
    fn buttons(&self, id: &str) -> Vec<Rect> {
        let shown = product::shown_by(self.pid).into_iter();
        let mut parts = shown.filter_map(|w| self.reader.find(w, id).ok());
        let part = parts.next();
        let mut found = part.map_or_else(Vec::new, |p| self.all_in(&p, UIA_ButtonControlTypeId));
        found.sort_by_key(|r| r.x);
        found
    }

    /// The boxes of everything of the type `of` in its other windows, line by line and each from the left.
    fn shown(&self, of: UIA_CONTROLTYPE_ID) -> Vec<Rect> {
        let all = self.others(of).into_iter();
        all.map(|(at, _)| at).collect()
    }

    /// The thing to tick that `n` others stand before, with its name.
    fn tile(&self, n: usize) -> Option<Read> {
        self.others(UIA_CheckBoxControlTypeId).into_iter().nth(n)
    }

    /// The part of a measured view that `spot` is, with its name, in the window that is the view's `host`.
    pub fn says(&self, spot: &Spot, host: Host) -> Option<Read> {
        match spot {
            Spot::Tile(n) => self.tile(*n),
            Spot::Foot(side) => self.foot(*side),
            Spot::Answers | Spot::Later => self.answer(spot),
            Spot::Item(n) => self.item(*n),
            Spot::Buttons(_) | Spot::Window(_) => self.find(spot).map(|at| (at, String::new())),
            Spot::Part(id) => {
                let window = host
                    .title()
                    .map_or(Some(self.keyboard), |t| self.titled(t))?;
                element(&self.reader.find(window, id).ok()?)
            }
            _ => None,
        }
    }

    /// The box around the scroll pad's frame; none while it does not show.
    pub fn frame(&self) -> Option<Rect> {
        let title = ftl::every(OUTLINE).ok()?;
        let shown = product::shown_by(self.pid).into_iter();
        let edges = shown.filter(|&w| title.contains(&win::title(w)));
        edges.filter_map(box_of).reduce(area::union)
    }

    /// Everything of the type `of` in its other windows with its name, line by line and each from the left.
    #[allow(unsafe_code, reason = "UI Automation calls on our client.")]
    fn others(&self, of: UIA_CONTROLTYPE_ID) -> Vec<Read> {
        let shown = product::shown_by(self.pid).into_iter();
        let others = shown.filter(|&w| w != self.keyboard);
        let all = others.filter_map(|w| {
            // SAFETY: a plain call; a dead window gives an error.
            let root = unsafe { self.reader.auto().ElementFromHandle(w) }.ok()?;
            Some(self.named_in(&root, of))
        });
        read::sorted(all.flatten().collect())
    }

    /// The button on this `side` of the foot of Settings, with its name.
    fn foot(&self, side: Side) -> Option<Read> {
        let all = self.others(UIA_ButtonControlTypeId);
        let list = window::list().and_then(|id| self.part(&id));
        read::foot(window::pager().map(|id| self.part(&id)), list, all, side)
    }

    /// Every window of it that shows, without those that go along with the pointer and those that only draw a shadow or the
    /// frame around a page. The shadow of one of Snip's has that one's title and lies behind it.
    pub fn windows(&self) -> Vec<Rect> {
        let named = |key: &str| ftl::every(key).unwrap_or_default();
        let not = [POINTER, SHADOW, OUTLINE].map(named);
        let snaps = Host::SNAPS.iter().filter_map(|host| host.title());
        let snaps: Vec<String> = snaps.flat_map(named).collect();
        let mut seen = BTreeSet::new();
        let shown = product::shown_by(self.pid).into_iter();
        let own = shown.filter(|&w| {
            let title = win::title(w);
            let first = !snaps.contains(&title) || seen.insert(title.clone());
            first && !not.iter().flatten().any(|t| *t == title)
        });
        own.filter_map(box_of).collect()
    }

    /// The badge at the pointer, where a screen reader finds it.
    #[allow(unsafe_code, reason = "A UI Automation call on our client.")]
    fn badge(&self) -> Option<Rect> {
        let window = self.titled(POINTER)?;
        // SAFETY: a plain call; a dead window gives an error.
        let root = unsafe { self.reader.auto().ElementFromHandle(window) }.ok()?;
        let texts = self.all_in(&root, UIA_TextControlTypeId);
        texts.into_iter().next()
    }

    /// Where the theme lays the badge beside the pointer while its window shows; none for any other part. It is the
    /// badge without its word, so nothing may be `held`.
    pub fn guess(&self, spot: &Spot, held: bool) -> Option<Rect> {
        let shows = *spot == Spot::Badge && !held && self.titled(POINTER).is_some();
        let at = live::now().filter(|_| shows).map(|(at, _)| at);
        at.map(|p: Point| self.ring.badge(p, self.scale))
    }

    /// The boxes of everything of the type `of` in `root` that takes room, as UI Automation gives them.
    fn all_in(&self, root: &IUIAutomationElement, of: UIA_CONTROLTYPE_ID) -> Vec<Rect> {
        let all = self.named_in(root, of).into_iter();
        all.map(|(at, _)| at).collect()
    }

    /// Everything of the type `of` in `root` that takes room, with its name, as UI Automation gives them.
    #[allow(
        unsafe_code,
        reason = "UI Automation calls on objects this client made."
    )]
    fn named_in(&self, root: &IUIAutomationElement, of: UIA_CONTROLTYPE_ID) -> Vec<Read> {
        let found = || -> windows::core::Result<Vec<Read>> {
            // SAFETY: plain calls on live UI Automation objects; what is gone meanwhile gives an error.
            unsafe {
                let of = VARIANT::from(of.0);
                let auto = self.reader.auto();
                let of = auto.CreatePropertyCondition(UIA_ControlTypePropertyId, &of)?;
                let all = root.FindAll(TreeScope_Descendants, &of)?;
                let each = 0..all.Length()?;
                let one = |n| {
                    let e = all.GetElement(n)?;
                    let at = area::from_win(&e.CurrentBoundingRectangle()?);
                    Ok((at, e.CurrentName()?.to_string()))
                };
                each.map(one).collect()
            }
        };
        // One that goes while they are read gives an error: then they are read anew from the window.
        let mut found = found().or_else(|_| found()).unwrap_or_default();
        found.retain(|(r, _)| r.w > 0 && r.h > 0);
        found
    }

    /// Key `id` is on.
    pub fn lit(&self, id: &str) -> Result<bool, String> {
        self.reader
            .toggled(self.keyboard, id)
            .map(|on| on == Some(true))
    }

    /// The keyboard names itself in language `lang`.
    pub fn speaks(&self, lang: &str) -> Result<bool, String> {
        let id = &board::id_of(TELLS)?;
        let want = ftl::of(lang, &format!("{NAME}{id}"))?;
        let keys = self.reader.walk(self.keyboard)?;
        Ok(keys.iter().any(|k| k.id == *id && k.name == want))
    }
}

/// The box of `e` with its name; none when it takes no room.
#[allow(unsafe_code, reason = "Plain property reads on a live element.")]
fn element(e: &IUIAutomationElement) -> Option<Read> {
    // SAFETY: plain property reads on a live element; one that is gone gives an error.
    let (at, name) = unsafe { (e.CurrentBoundingRectangle(), e.CurrentName()) };
    let at = area::from_win(&at.ok()?);
    (at.w > 0 && at.h > 0).then_some((at, name.ok()?.to_string()))
}

/// The box of window `w`.
fn box_of(w: HWND) -> Option<Rect> {
    win::rect(w).ok().map(|r| area::from_win(&r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_that_tells_the_language_has_another_name_in_each() {
        let id = board::id_of(TELLS).expect("on the board");
        let names = ftl::every(&format!("{NAME}{id}")).expect("in every language");
        let all: BTreeSet<_> = names.iter().collect();
        assert_eq!((all.len(), names.len()), (3, 3), "{names:?}");
    }

    #[test]
    fn the_pointers_window_and_every_turned_key_have_a_name_in_each_language() {
        let table = crate::shots::table::tests::shipped();
        assert!(
            [POINTER, SHADOW, OUTLINE]
                .iter()
                .all(|key| ftl::every(key).is_ok())
        );
        let turned: BTreeSet<_> = table.zoom.iter().flat_map(|z| table.turned(z)).collect();
        assert_eq!(
            turned.into_iter().collect::<Vec<_>>(),
            [
                "altgr",
                "caps",
                "ctrl",
                "grab",
                "rclick",
                "shift",
                "shortcuts"
            ]
        );
        for lang in &table.lang {
            for id in table.zoom.iter().flat_map(|z| table.turned(z)) {
                let name = ftl::of(&lang.name, &format!("{NAME}{id}"));
                assert!(name.is_ok_and(|n| !n.is_empty()), "{} {id}", lang.name);
            }
        }
    }
}
