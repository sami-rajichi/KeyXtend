//! The Linux selection watch over `kx_platform::selection`'s run: ears on one connection to the accessibility bus hear
//! each focus, caret and selection change, and a look asks the element heard last on another connection: its kind, its
//! selection or caret, and their boxes, which on Wayland count only where an app knows its screen place.

use super::place::{caret, lines, near, placed};
use crate::Server;
use crate::a11y::{Ears, Fault, Heard, Mine, Node, Origin, Tree, Wants};
use crate::clip;
use crate::x11::{X, areas, lock};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    Rect, Screen, SelConfig, SelError, SelKind, SelRun, SelSpot, SelectionWatch, same_box,
};
use kx_platform::selection::{Inbox, Ours, SelProbe, Shared, Tell, late, serve, spawn};
use std::process;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The name of the thread that hears the changes.
const EARS: &str = "kx-sel-ears";

/// The focused box's selection over the accessibility bus, for the app to register under `SelectionWatchKey`.
#[derive(Clone, Copy, Debug)]
pub struct LinuxSelectionWatch {
    server: Server,
}

impl LinuxSelectionWatch {
    /// The watch on a session of `server`.
    #[must_use]
    pub const fn new(server: Server) -> Self {
        Self { server }
    }
}

impl SelectionWatch for LinuxSelectionWatch {
    fn watch(&self, cfg: SelConfig, tell: Tell) -> Result<Box<dyn SelRun>, SelError> {
        let wayland = self.server == Server::Wayland;
        let me = process::id();
        spawn(cfg, tell, move |inbox, shared, cfg| {
            work(me, wayland, inbox, shared, cfg);
        })
    }
}

/// The element heard last: the one with the focus, or the one whose selection changed in its app; `None` before any,
/// or once its window was left.
type Last = Arc<Mutex<Option<Node>>>;

/// Says whose an element is over a connection of its own.
struct Whose {
    tree: Tree,
    mine: Mine,
}

impl Ours for Whose {
    /// `None` is no element heard.
    type El = Option<Node>;

    fn ours(&self, el: &Option<Node>) -> bool {
        el.as_ref().is_some_and(|n| self.mine.ours(&self.tree, n))
    }
}

/// The watch thread's probe: its connection, the element heard last, the X server for the screens, and the session.
struct LinSel {
    whose: Whose,
    last: Last,
    x: Option<X>,
    wayland: bool,
}

impl Ours for LinSel {
    type El = Option<Node>;

    fn ours(&self, el: &Option<Node>) -> bool {
        self.whose.ours(el)
    }
}

impl SelProbe for LinSel {
    fn focused(&self, _by: Instant) -> Result<Option<Node>, SelError> {
        Ok(lock(&self.last).clone())
    }

    fn spot(&self, el: &Option<Node>, by: Instant) -> Result<SelSpot, SelError> {
        let tree = &self.whose.tree;
        let Some(node) = el else {
            return Ok(blank(0, SelKind::Closed));
        };
        late(by)?;
        let kind = tree.facts(node).chips(tree.t, || tree.hides(node));
        let mut spot = blank(node.id(), kind);
        if kind == SelKind::Closed {
            return Ok(spot);
        }
        late(by)?;
        if let Some((from, to)) = selection(tree, node)? {
            spot.selected = true;
            (spot.first, spot.last) = self.lines(node, from, to, by);
            spot.unplaced = spot.first.is_none();
        } else {
            spot.caret = self.caret(node, by);
        }
        spot.screen = self.screen(spot.last.or(spot.caret));
        Ok(spot)
    }

    fn still(&self, el: &Option<Node>, box_id: u64, by: Instant) -> bool {
        let tree = &self.whose.tree;
        el.as_ref().is_some_and(|node| {
            same_box(node.id(), box_id)
                && late(by).is_ok()
                && matches!(selection(tree, node), Ok(Some(_)))
        })
    }

    fn read(
        &self,
        el: &Option<Node>,
        max_chars: u16,
        by: Instant,
    ) -> Result<Redacted<String>, SelError> {
        let tree = &self.whose.tree;
        let node = el.as_ref().ok_or(SelError::Closed)?;
        let Some((from, to)) = selection(tree, node)? else {
            return Ok(Redacted::new(String::new()));
        };
        late(by)?;
        let end = to.min(from.saturating_add(i32::from(max_chars)));
        let text = tree.read(node, from, end)?;
        Ok(Redacted::new(text.chars().take(max_chars.into()).collect()))
    }

    fn clip_holds(&self) -> bool {
        clip::holds(self.wayland)
    }

    fn looked(&self, _el: &Option<Node>, _spot: &SelSpot, _late: bool) {}
}

impl LinSel {
    /// The box `ask` tells from the screen, when it may be trusted; on Wayland the window's box is asked too.
    fn placed(&self, ask: impl Fn(Origin) -> Result<Rect, Fault>) -> Option<Rect> {
        let screen = ask(Origin::Screen).ok();
        let window = screen
            .filter(|_| self.wayland)
            .and_then(|_| ask(Origin::Window).ok());
        placed(screen, window, self.wayland)
    }

    /// The first and last line boxes of `node`'s selection from `from` to `to`; `None` when they cannot be trusted.
    fn lines(&self, node: &Node, from: i32, to: i32, by: Instant) -> (Option<Rect>, Option<Rect>) {
        let tree = &self.whose.tree;
        let Some(all) = self.placed(|o| tree.span(node, from, to, o)) else {
            return (None, None);
        };
        let char = |at: i32| {
            let found = late(by)
                .ok()
                .and_then(|()| tree.char(node, at, Origin::Screen).ok());
            found.filter(|r| r.h > 0)
        };
        let (first, last) = lines(all, char(from), char(to.saturating_sub(1)));
        (Some(first), Some(last))
    }

    /// The box of `node`'s caret; `None` when it has none or it cannot be trusted.
    fn caret(&self, node: &Node, by: Instant) -> Option<Rect> {
        let tree = &self.whose.tree;
        let at = tree.caret(node).ok().flatten()?;
        late(by).ok()?;
        let own = self.placed(|o| tree.char(node, at, o));
        let before = || {
            let b = at.checked_sub(1).filter(|b| *b >= 0)?;
            self.placed(|o| tree.char(node, b, o))
        };
        caret(own, own.is_none().then(before).flatten())
    }

    /// The screen that holds `r`, else the primary one, whose scale a strip by the keyboard measures with; the default
    /// when none is told.
    fn screen(&self, r: Option<Rect>) -> Screen {
        let screens = self.x.as_ref().map(areas).unwrap_or_default();
        near(&screens, r).unwrap_or_default()
    }
}

/// A spot of box `box_id` of `kind` that shows no selection, caret or box yet.
fn blank(box_id: u64, kind: SelKind) -> SelSpot {
    SelSpot {
        box_id,
        kind,
        selected: false,
        first: None,
        last: None,
        caret: None,
        screen: Screen::default(),
        unplaced: false,
    }
}

/// `node`'s first selection that holds text; an element with no text holds none, and a late app times out.
fn selection(tree: &Tree, node: &Node) -> Result<Option<(i32, i32)>, SelError> {
    match tree.selection(node) {
        Ok(found) => Ok(found),
        Err(Fault::Refused) => Ok(None),
        Err(Fault::Late) => Err(SelError::TimedOut),
    }
}

/// The watch thread's body for process `me`: two connections to the accessibility bus and the ears, then each job in
/// turn until the run drops.
fn work(me: u32, wayland: bool, inbox: Inbox, shared: &Arc<Shared>, cfg: SelConfig) {
    let wait = Duration::from_millis(cfg.read_ms.into());
    let (Some(ask), Some(tell)) = (Tree::join(wait), Tree::join(wait)) else {
        return shared.fail("no accessibility bus answered");
    };
    let last = Last::default();
    let (theirs, kept) = (Arc::clone(shared), Arc::clone(&last));
    let whose = Whose {
        tree: tell,
        mine: Mine::new(me),
    };
    let hear = move |heard: Heard| {
        let tree = &whose.tree;
        let back = retaken(&kept, &heard, |n| tree.facts(n).focused(tree.t));
        if follow(&kept, heard, back) {
            let el = lock(&kept).clone();
            theirs.moved(&whose, &el);
        }
    };
    let Some(_ears) = Ears::start(EARS, wait, Wants::Selection, hear) else {
        return shared.fail("the accessibility bus tells no selection");
    };
    let probe = LinSel {
        whose: Whose {
            tree: ask,
            mine: Mine::new(me),
        },
        last,
        x: X::open().ok(),
        wayland,
    };
    for job in inbox {
        serve(&probe, job);
    }
}

/// Whether `heard` is another app's selection or caret in a box that `focused` finds holding the focus, as GNOME's shell
/// takes the focus as a menu closes and the app never tells it got it back. It runs before `follow`, so no call runs
/// under the lock.
fn retaken(last: &Last, heard: &Heard, focused: impl FnOnce(&Node) -> bool) -> bool {
    let (Heard::Selected(node) | Heard::Caret(node)) = heard else {
        return false;
    };
    let other = lock(last).as_ref().is_some_and(|n| n.app != node.app);
    other && focused(node)
}

/// Keeps what was `heard` as the element a look asks, and says whether it changed what a look sees. Only changes in
/// the app heard last count, but a selection or a caret heard before any focus, as after the watch starts, or one
/// `back` in the focus; KDE's apps send no selection event, so their caret's move stands for it.
fn follow(last: &Last, heard: Heard, back: bool) -> bool {
    let mut last = lock(last);
    let its = |app: &str| last.as_ref().is_some_and(|n| n.app == app);
    match heard {
        Heard::Focus(node) => *last = Some(node),
        Heard::Selected(node) if back || last.is_none() || its(&node.app) => *last = Some(node),
        Heard::Caret(node) if back || last.is_none() => *last = Some(node),
        Heard::Left(app) if its(&app) => *last = None,
        Heard::Caret(node) => return its(&node.app),
        Heard::Turned(node) => return last.as_ref() == Some(&node),
        Heard::Selected(_) | Heard::Left(_) => return false,
    }
    true
}

#[cfg(test)]
mod tests;
