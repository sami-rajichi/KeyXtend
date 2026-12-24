//! The focused box on macOS (P15, ADR-0033, ADR-0088): its kind on each focus change, its caret's moves, and at most a
//! few words before its caret on ask, never in a password box, a terminal or a box of unknown kind. The run is
//! `kx_platform::field`'s; this side only says which element has the focus and reads it.

mod read;

use crate::ax::{Ears, Element, Rang, SHIPPED, Table, secure_input, set_wait};
use crate::front;
use kx_module_api::ports::{
    FieldChange, FieldConfig, FieldEnds, FieldError, FieldKind, FieldRead, FieldRun, FieldWatch,
};
use kx_platform::field::{BoxFacts, Job, Probe, Reader, Shared, Tell, attend, kind, spawn};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::process;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// The name of the thread that looks at each focus change and caret move.
const EARS: &str = "kx-field-ears";

/// The focused-box watch over the accessibility elements.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacFieldWatch;

impl FieldWatch for MacFieldWatch {
    fn watch(&self, cfg: FieldConfig, tell: Tell) -> Result<Box<dyn FieldRun>, FieldError> {
        spawn(cfg, tell, work)
    }
}

/// Says whose an element is and what box; and reads it, never more than `chars` UTF-16 units at once.
#[derive(Copy, Clone)]
struct Boxes {
    table: &'static Table,
    chars: u16,
}

impl Boxes {
    /// What kind of box `el` is. One whose app tells nothing is unknown, as is any box while some app holds the keyboard
    /// for a password.
    fn kind(&self, el: Option<&Element>) -> FieldKind {
        el.map_or(FieldKind::Unknown, |el| {
            self.named(el, self.facts(el).unwrap_or_default())
        })
    }

    /// The kind of `el` by its `facts`.
    fn named(&self, el: &Element, facts: BoxFacts) -> FieldKind {
        kind(facts, || !el.writes(&self.table.names.value))
    }

    /// The facts the rule needs; a refused one leaves the box unknown.
    fn facts(&self, el: &Element) -> Result<BoxFacts, FieldError> {
        let t = self.table;
        let role = el.text(t, &t.names.role)?.unwrap_or_default();
        let subrole = el.text(t, &t.names.subrole)?;
        let app = el.pid().and_then(front::bundle).unwrap_or_default();
        Ok(BoxFacts {
            password: Some(subrole.as_ref() == Some(&t.roles.password)),
            known: true,
            hidden: secure_input() || t.closed(&app),
            text: t.roles.text.contains(&role),
            read_only: false,
        })
    }
}

/// A hash of `el`, which names it while it lives.
fn id(el: &Element) -> u64 {
    let mut hash = DefaultHasher::new();
    el.hash(&mut hash);
    hash.finish()
}

impl Probe for Boxes {
    /// `None` is an app in front that tells no element.
    type El = Option<Element>;

    fn ours(&self, el: &Option<Element>) -> bool {
        let pid = el.as_ref().and_then(Element::pid);
        pid.and_then(|pid| u32::try_from(pid).ok()) == Some(process::id())
    }

    fn change(&self, el: &Option<Element>) -> Option<FieldChange> {
        let Some(el) = el else {
            return Some(FieldChange::UNSEEN);
        };
        Some(FieldChange {
            kind: self.named(el, self.facts(el).ok()?),
            box_id: id(el),
        })
    }
}

impl Reader for Boxes {
    fn focused(&self) -> Result<Option<Element>, FieldError> {
        let all = Element::system().ok_or(FieldError::Unavailable)?;
        let focused = &self.table.names.focused;
        match all.element(self.table, focused) {
            Ok(Some(el)) => Ok(Some(el)),
            // Some apps answer for themselves alone.
            Ok(None) | Err(FieldError::Refused) => match front::pid().and_then(Element::app) {
                Some(app) => app.element(self.table, focused),
                None => Ok(None),
            },
            Err(e) => Err(e),
        }
    }

    fn before_cursor(
        &self,
        el: &Option<Element>,
        max_words: u8,
        by: Instant,
    ) -> Result<FieldRead, FieldError> {
        let kind = self.kind(el.as_ref());
        let text = match el.as_ref().filter(|_| kind.reads()) {
            Some(el) => read::before(self.table, el, max_words, self.chars, by)?,
            None => None,
        };
        Ok(FieldRead { kind, text })
    }

    fn ends_with(
        &self,
        el: &Option<Element>,
        text: &str,
        by: Instant,
    ) -> Result<FieldEnds, FieldError> {
        let kind = self.kind(el.as_ref());
        match el.as_ref().filter(|_| kind.reads()) {
            Some(el) => read::ends(self.table, el, kind, text, by),
            None => Ok(FieldEnds::new(kind, Some(false))),
        }
    }
}

/// The watch thread's body: the ears that look at each focus change, then each read in turn until the run drops.
fn work(inbox: &Receiver<Job>, shared: &Arc<Shared>, cfg: FieldConfig) {
    let Some(table) = SHIPPED.as_ref() else {
        return shared.fail("the accessibility table does not read");
    };
    set_wait(Duration::from_millis(cfg.read_ms.into()));
    let boxes = Boxes {
        table,
        chars: cfg.read_chars,
    };
    let theirs = Arc::clone(shared);
    let look = move |why| match why {
        Rang::Focus => theirs.look(&boxes),
        Rang::Caret => theirs.caret(&boxes, &boxes.focused().unwrap_or_default()),
    };
    let Ok(_ears) = Ears::start(EARS, look) else {
        return shared.fail("the thread that hears the focus did not start");
    };
    attend(&boxes, inbox, shared);
}
