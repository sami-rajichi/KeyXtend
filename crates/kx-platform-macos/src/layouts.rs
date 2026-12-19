//! The layouts on macOS (P15): the enabled input sources that are keyboard layouts, each with every key read once from
//! its own table, so labels, typing and shortcuts agree. The reads run on the main thread, and every use takes the last
//! one; `tis` reads the real sources and tests give fakes.

#[cfg(target_os = "macos")]
mod tis;

#[cfg(target_os = "macos")]
pub(crate) use tis::Tis;

use crate::keycodes::{KEYCODES, Keycodes};
use crate::keymap::Keymap;
use kx_module_api::ports::{KeyChars, LangFacts, LayoutId, LayoutSource, Scan, SwitchError};
use serde::Deserialize;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a read stays fresh, compiled in.
static FRESH: LazyLock<Duration> = LazyLock::new(|| {
    let table = toml::from_str::<Table>(include_str!("layouts.toml"));
    Duration::from_millis(table.map_or(0, |t| t.fresh_ms))
});

/// FNV-1a's 64-bit offset basis and prime (Fowler, Noll and Vo).
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// The table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    fresh_ms: u64,
}

/// One installed layout.
#[derive(Clone, Debug)]
pub(crate) struct Layout {
    pub id: LayoutId,
    pub facts: LangFacts,
    pub map: Arc<Keymap>,
}

/// What one read of the system saw.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    /// The enabled layouts, in the system's order.
    pub layouts: Vec<Layout>,
    /// The layout in front; `None` while an input method without keys of its own is.
    pub front: Option<LayoutId>,
    /// The keyboard has an ISO shape, whose two odd keys macOS swaps.
    pub iso: bool,
}

impl Seen {
    /// Layout `id`.
    fn layout(&self, id: LayoutId) -> Option<&Layout> {
        self.layouts.iter().find(|l| l.id == id)
    }

    /// The layout in front, else the first one.
    pub(crate) fn typing(&self) -> Option<&Layout> {
        let front = self.front.and_then(|id| self.layout(id));
        front.or_else(|| self.layouts.first())
    }
}

/// Where the layouts come from.
pub(crate) trait Sources: Send + Sync + 'static {
    /// Reads the system afresh, keeping what `last` already read; `None` when it cannot be read now.
    fn read(&self, last: &Seen) -> Option<Seen>;

    /// Runs `work` where a read may run, after the caller's own work.
    fn later(&self, work: Box<dyn FnOnce() + Send>);

    /// Asks the system to bring layout `id` to the front: `Some(false)` when it refused, `None` when it has not answered.
    fn pick(&self, id: LayoutId) -> Option<bool>;

    /// True while Caps Lock is on.
    fn caps_on(&self) -> bool;
}

/// The last read, when it was made, and whether another is on its way.
#[derive(Default)]
struct Kept {
    seen: Arc<Seen>,
    at: Option<Instant>,
    asked: bool,
}

/// The layouts over `S`, shared by the layout source, the injector and the shortcuts.
pub(crate) struct Layouts<S> {
    sources: S,
    kept: Mutex<Kept>,
}

impl<S: Sources> Layouts<S> {
    /// Layouts that read `sources` at their first use.
    pub(crate) fn new(sources: S) -> Arc<Self> {
        Arc::new(Self {
            sources,
            kept: Mutex::default(),
        })
    }

    /// The last read: made now when there is none, else as it is, with a fresh one to follow once it is old.
    pub(crate) fn seen(self: &Arc<Self>) -> Arc<Seen> {
        let (seen, at) = {
            let kept = self.lock();
            (Arc::clone(&kept.seen), kept.at)
        };
        let Some(at) = at else {
            return self.read();
        };
        if at.elapsed() >= *FRESH && !std::mem::replace(&mut self.lock().asked, true) {
            let me = Arc::clone(self);
            self.sources.later(Box::new(move || drop(me.read())));
        }
        seen
    }

    /// Reads the system now and keeps it; the last read stays when it cannot be read.
    fn read(&self) -> Arc<Seen> {
        let last = Arc::clone(&self.lock().seen);
        let fresh = self.sources.read(&last).map(Arc::new);
        let mut kept = self.lock();
        kept.asked = false;
        if let Some(seen) = fresh {
            kept.seen = seen;
            kept.at = Some(Instant::now());
        }
        Arc::clone(&kept.seen)
    }

    /// The kept read; nothing is left half changed, so a poisoned lock is still used.
    fn lock(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The id of the input source named `name`: the same at every start, so a saved layout is found again.
fn id_of(name: &str) -> LayoutId {
    let hash = name
        .bytes()
        .fold(FNV_BASIS, |h, b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME));
    LayoutId::new(hash)
}

/// What layout `id` shows on each of `scans`.
fn chars(seen: &Seen, codes: &Keycodes, id: LayoutId, scans: &[Scan]) -> Vec<KeyChars> {
    let map = seen.layout(id).map(|l| &l.map);
    let one = |&s: &Scan| Some(map?.chars(codes.code(s, seen.iso)?));
    scans.iter().map(|s| one(s).unwrap_or_default()).collect()
}

/// The layout source over the shared layouts.
impl<S: Sources> LayoutSource for Shared<S> {
    fn installed(&self) -> Vec<LayoutId> {
        self.0.seen().layouts.iter().map(|l| l.id).collect()
    }

    /// macOS keeps one layout for every app, unless the user turned on one per document; the one in front counts.
    fn foreground(&self) -> Option<LayoutId> {
        self.0.seen().front
    }

    fn keys(&self, layout: LayoutId, scans: &[Scan]) -> Vec<KeyChars> {
        let Some(codes) = KEYCODES.as_ref() else {
            return vec![KeyChars::default(); scans.len()];
        };
        chars(&self.0.seen(), codes, layout, scans)
    }

    fn facts(&self, layout: LayoutId) -> LangFacts {
        let seen = self.0.seen();
        seen.layout(layout)
            .map(|l| l.facts.clone())
            .unwrap_or_default()
    }

    fn caps_on(&self) -> bool {
        self.0.sources.caps_on()
    }

    fn types_any(&self, layout: LayoutId, key: Scan, held: &[Scan]) -> bool {
        let seen = self.0.seen();
        let Some((codes, l)) = KEYCODES.as_ref().zip(seen.layout(layout)) else {
            return false;
        };
        let code = |s: &Scan| codes.code(*s, seen.iso);
        let held: Vec<_> = held
            .iter()
            .filter_map(code)
            .filter_map(|c| codes.modifier(c))
            .collect();
        let kinds: Vec<_> = held.iter().map(|m| m.kind).collect();
        code(&key).is_some_and(|c| l.map.types_any(c, &kinds))
    }

    fn request(&self, layout: LayoutId) -> Result<(), SwitchError> {
        if self.0.seen().layout(layout).is_none() {
            return Err(SwitchError::NotInstalled);
        }
        let picked = self.0.sources.pick(layout);
        self.0.read();
        // No answer yet is no refusal: the switch is on its way.
        if picked == Some(false) {
            return Err(SwitchError::Refused);
        }
        Ok(())
    }
}

/// The shared layouts as the port.
struct Shared<S>(Arc<Layouts<S>>);

/// The one set of layouts labels, typing and shortcuts share, so one read serves all three.
#[cfg(target_os = "macos")]
pub(crate) fn shared() -> Arc<Layouts<Tis>> {
    static SHARED: LazyLock<Arc<Layouts<Tis>>> = LazyLock::new(|| Layouts::new(Tis));
    Arc::clone(&SHARED)
}

/// The layouts this Mac has turned on.
#[cfg(target_os = "macos")]
#[must_use]
pub fn source() -> Arc<dyn LayoutSource> {
    Arc::new(Shared(shared()))
}

#[cfg(test)]
mod tests;
