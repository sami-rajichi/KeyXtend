//! The focused box on Linux (P15, ADR-0033, ADR-0086): its kind on each focus change, its caret's moves, and at most a
//! few words before its caret on ask, never in a password box, a terminal or a box of unknown kind. The run is
//! `kx_platform::field`'s; this side only says which element has the focus and reads it.

mod read;

use crate::a11y::{Ears, Heard, Node, Tree};
use crate::x11::lock;
use kx_module_api::ports::{
    FieldChange, FieldConfig, FieldEnds, FieldError, FieldKind, FieldRead, FieldRun, FieldWatch,
};
use kx_platform::field::{Job, Probe, Reader, Shared, Tell, kind, serve, spawn};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::process;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The name of the thread that hears focus changes and caret moves.
const EARS: &str = "kx-field-ears";

/// The focused-box watch over the accessibility bus.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxFieldWatch;

impl FieldWatch for LinuxFieldWatch {
    fn watch(&self, cfg: FieldConfig, tell: Tell) -> Result<Box<dyn FieldRun>, FieldError> {
        let me = process::id();
        spawn(cfg, tell, move |inbox, shared, cfg| {
            work(me, inbox, shared, cfg);
        })
    }
}

/// The element with the focus, as heard last; `None` before any, or once its window was left.
type Last = Arc<Mutex<Option<Node>>>;

/// Says whose an element is, ours being process `me`, and what box, over the connection `tree`.
struct Boxes {
    tree: Tree,
    me: u32,
    /// The app asked last whether it is ours, and the answer, as its name never changes hands.
    whose: Mutex<Option<(String, bool)>>,
}

impl Boxes {
    /// What tells over `tree` for process `me`.
    fn new(tree: Tree, me: u32) -> Self {
        Self {
            tree,
            me,
            whose: Mutex::default(),
        }
    }
}

impl Probe for Boxes {
    /// `None` is a window whose app tells nothing.
    type El = Option<Node>;

    fn ours(&self, el: &Option<Node>) -> bool {
        let Some(node) = el else {
            return false;
        };
        let mut whose = lock(&self.whose);
        if let Some((_, ours)) = whose.as_ref().filter(|(app, _)| *app == node.app) {
            return *ours;
        }
        let ours = self.tree.is(&node.app, self.me);
        *whose = Some((node.app.clone(), ours));
        ours
    }

    fn change(&self, el: &Option<Node>) -> FieldChange {
        FieldChange {
            kind: self.kind(el.as_ref()),
            box_id: el.as_ref().map_or(0, id),
        }
    }
}

impl Boxes {
    /// What kind of box `node` is. One of a single line that shows marks for letters is a password box too, whatever
    /// role its app gave it.
    fn kind(&self, node: Option<&Node>) -> FieldKind {
        let Some(node) = node else {
            return FieldKind::Unknown;
        };
        let (facts, t) = (self.tree.facts(node), self.tree.t);
        match kind(facts.boxed(t), || false) {
            FieldKind::Text if facts.one_line(t) && self.tree.hides(node) => FieldKind::Password,
            kind => kind,
        }
    }
}

/// A hash of `node`, which names it while it lives.
fn id(node: &Node) -> u64 {
    let mut hash = DefaultHasher::new();
    node.hash(&mut hash);
    hash.finish()
}

/// Reads the box heard last, never more than `chars` characters at once.
struct Read {
    boxes: Boxes,
    last: Last,
    chars: u16,
}

impl Probe for Read {
    type El = Option<Node>;

    fn ours(&self, el: &Option<Node>) -> bool {
        self.boxes.ours(el)
    }

    fn change(&self, el: &Option<Node>) -> FieldChange {
        self.boxes.change(el)
    }
}

impl Reader for Read {
    fn focused(&self) -> Result<Option<Node>, FieldError> {
        Ok(lock(&self.last).clone())
    }

    fn before_cursor(
        &self,
        el: &Option<Node>,
        max_words: u8,
        by: Instant,
    ) -> Result<FieldRead, FieldError> {
        let kind = self.boxes.kind(el.as_ref());
        let text = match el.as_ref().filter(|_| kind.reads()) {
            Some(node) => read::before(&self.boxes.tree, node, max_words, self.chars, by)?,
            None => None,
        };
        Ok(FieldRead { kind, text })
    }

    fn ends_with(
        &self,
        el: &Option<Node>,
        text: &str,
        by: Instant,
    ) -> Result<FieldEnds, FieldError> {
        let kind = self.boxes.kind(el.as_ref());
        match el.as_ref().filter(|_| kind.reads()) {
            Some(node) => read::ends(&self.boxes.tree, node, kind, text, by),
            None => Ok(FieldEnds::new(kind, Some(false))),
        }
    }
}

/// The watch thread's body for process `me`: the accessibility bus and the ears, then each read in turn until the run
/// drops.
fn work(me: u32, inbox: &Receiver<Job>, shared: &Arc<Shared>, cfg: FieldConfig) {
    let wait = Duration::from_millis(cfg.read_ms.into());
    let (Some(ask), Some(tell)) = (Tree::join(wait), Tree::join(wait)) else {
        return shared.fail("no accessibility bus answered");
    };
    let last = Last::default();
    let (theirs, kept) = (Arc::clone(shared), Arc::clone(&last));
    let boxes = Boxes::new(tell, me);
    let hear = move |heard: Heard| {
        let Some(tells) = follow(&kept, heard) else {
            return;
        };
        let el = lock(&kept).clone();
        match tells {
            Tells::Box => theirs.moved(&boxes, &el),
            Tells::Caret => theirs.caret(&boxes, &el),
        }
    };
    let Some(_ears) = Ears::start(EARS, wait, hear) else {
        return shared.fail("the accessibility bus tells no focus");
    };
    let reader = Read {
        boxes: Boxes::new(ask, me),
        last,
        chars: cfg.read_chars,
    };
    for job in inbox {
        serve(&reader, job);
    }
}

/// What a thing heard says of the box with the focus.
enum Tells {
    /// Another box has it, or none, or its box turned into another kind.
    Box,
    /// Its caret moved.
    Caret,
}

/// Keeps what was `heard` as the element with the focus, and says what it tells; `None` when an app left, or moved a
/// caret, whose element has not the focus. A page may hold the caret in a part of its box, so the app alone is compared.
fn follow(last: &Last, heard: Heard) -> Option<Tells> {
    let mut last = lock(last);
    let its = |app: &str| last.as_ref().is_some_and(|n| n.app == app);
    match heard {
        Heard::Focus(node) => *last = Some(node),
        Heard::Turned(node) if last.as_ref() == Some(&node) => {}
        Heard::Left(app) if its(&app) => *last = None,
        Heard::Caret(app) if its(&app) => return Some(Tells::Caret),
        Heard::Turned(_) | Heard::Left(_) | Heard::Caret(_) => return None,
    }
    Some(Tells::Box)
}

#[cfg(test)]
mod tests;
