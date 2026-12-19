//! The layout source over scripted input sources: one read kept, fresh ones after a use, and a switch read at once.

use super::*;
use crate::keymap::tests::{arabic, french};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const FR: LayoutId = LayoutId::new(1);
const AR: LayoutId = LayoutId::new(2);

/// Two layouts whose switch may be refused, counting each read; a later read waits in `waiting`.
#[derive(Default)]
struct Fake {
    arabic: AtomicBool,
    refuses: bool,
    silent: bool,
    reads: AtomicUsize,
    waiting: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
}

fn layout(id: LayoutId, iso: &str, rtl: bool, map: Keymap) -> Layout {
    let facts = LangFacts {
        iso: iso.to_owned(),
        rtl,
        ..LangFacts::default()
    };
    Layout {
        id,
        facts,
        map: Arc::new(map),
    }
}

impl Sources for Fake {
    fn read(&self, _: &Seen) -> Option<Seen> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        let front = if self.arabic.load(Ordering::Relaxed) {
            AR
        } else {
            FR
        };
        (!self.silent).then(|| Seen {
            layouts: vec![
                layout(FR, "fr", false, french()),
                layout(AR, "ar", true, arabic()),
            ],
            front: Some(front),
            iso: false,
        })
    }

    fn later(&self, work: Box<dyn FnOnce() + Send>) {
        self.waiting.lock().unwrap().push(work);
    }

    fn pick(&self, id: LayoutId) -> Option<bool> {
        if !self.refuses {
            self.arabic.store(id == AR, Ordering::Relaxed);
        }
        Some(!self.refuses)
    }

    fn caps_on(&self) -> bool {
        false
    }
}

fn shared(fake: Fake) -> Shared<Fake> {
    Shared(Layouts::new(fake))
}

/// The scan codes of the keys that type "a" and "q" on AZERTY, Space and Right Shift.
const KEY_Q: Scan = Scan::new(0x10);
const KEY_A: Scan = Scan::new(0x1E);
const BAR: Scan = Scan::new(0x39);
const SHIFT: Scan = Scan::new(0x36);

#[test]
fn the_shipped_table_keeps_a_read_for_a_while() {
    assert!(!FRESH.is_zero());
}

#[test]
fn the_list_the_front_one_and_its_keys_come_from_one_read() {
    let s = shared(Fake::default());
    assert_eq!(s.installed(), [FR, AR]);
    assert_eq!(s.foreground(), Some(FR));
    let shown: Vec<String> = s
        .keys(FR, &[KEY_Q, KEY_A, BAR])
        .into_iter()
        .map(|k| k.base)
        .collect();
    assert_eq!(shown, ["a", "q", ""], "a space shows nothing");
    assert_eq!(s.keys(LayoutId::new(9), &[KEY_Q]), [KeyChars::default()]);
    assert!(s.facts(AR).rtl && s.facts(FR).iso == "fr");
    assert_eq!(s.facts(LayoutId::new(9)), LangFacts::default());
    assert_eq!(s.0.sources.reads.load(Ordering::Relaxed), 1);
}

#[test]
fn a_key_types_with_its_held_modifiers_even_a_space() {
    let s = shared(Fake::default());
    assert!(s.types_any(FR, BAR, &[]) && s.types_any(AR, KEY_A, &[SHIFT]));
    assert!(!s.types_any(AR, KEY_Q, &[]), "Arabic's part lacks it");
    assert!(!s.types_any(LayoutId::new(9), BAR, &[]));
}

#[test]
fn a_switch_is_read_at_once_and_a_refusal_changes_nothing() {
    let s = shared(Fake::default());
    assert_eq!(s.request(AR), Ok(()));
    assert_eq!(s.foreground(), Some(AR));
    assert_eq!(s.request(LayoutId::new(9)), Err(SwitchError::NotInstalled));
    let refusing = shared(Fake {
        refuses: true,
        ..Fake::default()
    });
    assert_eq!(refusing.request(AR), Err(SwitchError::Refused));
    assert_eq!(refusing.foreground(), Some(FR));
}

#[test]
fn an_old_read_is_used_while_one_fresh_read_follows() {
    let s = shared(Fake::default());
    let _ = s.installed();
    s.0.lock().at = Instant::now().checked_sub(*FRESH);
    s.0.sources.arabic.store(true, Ordering::Relaxed);
    assert_eq!(s.foreground(), Some(FR), "the last read");
    let _ = s.installed();
    let waiting = std::mem::take(&mut *s.0.sources.waiting.lock().unwrap());
    assert_eq!(waiting.len(), 1, "one read for both uses");
    for read in waiting {
        read();
    }
    assert_eq!(s.foreground(), Some(AR));
}

#[test]
fn sources_that_cannot_be_read_give_nothing_and_are_asked_again() {
    let s = shared(Fake {
        silent: true,
        ..Fake::default()
    });
    assert!(s.installed().is_empty() && s.foreground().is_none());
    assert_eq!(s.0.sources.reads.load(Ordering::Relaxed), 2);
    assert!(s.0.seen().typing().is_none());
}

#[test]
fn text_goes_by_the_layout_in_front_else_the_first() {
    let s = shared(Fake::default());
    s.request(AR).unwrap();
    assert_eq!(s.0.seen().typing().map(|l| l.id), Some(AR));
    let mut seen = (*s.0.seen()).clone();
    seen.front = None;
    assert_eq!(
        seen.typing().map(|l| l.id),
        Some(FR),
        "an input method in front"
    );
}

#[test]
fn an_id_is_the_names_fnv_hash_so_it_stays_at_every_start() {
    assert_eq!(
        id_of("a"),
        LayoutId::new(0xaf63_dc4c_8601_ec8c),
        "FNV's own vector"
    );
    assert_ne!(
        id_of("com.apple.keylayout.French"),
        id_of("com.apple.keylayout.French-PC")
    );
}
