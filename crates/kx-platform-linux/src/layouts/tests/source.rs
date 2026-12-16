//! The layout source's routing over fake ports: the desktop's list and its fallback, the list kept for its time, the
//! pick through `KWin`, GNOME's binding or X11, Wayland's refusal, and the layout in front.

use super::super::ports::{Desk, Front, Keyboard};
use super::super::source::{LinuxLayouts, Parts};
use super::super::{Name, TABLE, Table};
use crate::Desktop;
use crate::keymap::tests::{Kind, group, keymap, sym};
use crate::keymap::{Keymap, Rmlvo};
use kx_module_api::Mono;
use kx_module_api::ports::{LayoutId, LayoutSource, SwitchError};
use kx_platform_fake::FakeClock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use switch::FakeKeys;

/// KDE's kxkbrc listing US English then French.
const KXKBRC: &str = "[Layout]\nUse=true\nLayoutList=us,fr\n";
/// The X server's layouts.
const SERVER: &str = "us,fr";

/// A desktop that lists what the test says, with GNOME's order as the test sets it, counts its list reads and keeps
/// each pick.
#[derive(Default)]
struct FakeDesk {
    gnome: Option<Vec<(String, String)>>,
    mru: Mutex<Option<Vec<(String, String)>>>,
    kxkbrc: Option<String>,
    front: Option<u32>,
    pick: Option<bool>,
    reads: AtomicUsize,
    picked: Mutex<Vec<u32>>,
}

impl Desk for FakeDesk {
    fn gnome_sources(&self, _: &'static Table) -> Option<Vec<(String, String)>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.gnome.clone()
    }

    fn gnome_mru(&self, _: &'static Table) -> Option<Vec<(String, String)>> {
        self.mru.lock().unwrap().clone()
    }

    fn kxkbrc(&self, _: &'static Table) -> Option<String> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.kxkbrc.clone()
    }

    fn kde_front(&self, _: &'static Table) -> Option<u32> {
        self.front
    }

    fn kde_pick(&self, _: &'static Table, index: u32) -> Option<bool> {
        self.picked.lock().unwrap().push(index);
        self.pick
    }
}

/// An X server holding `layouts` at `group`, each layout's key 24 typing its name's first letter.
#[derive(Default)]
struct FakeXkb {
    layouts: String,
    group: u32,
    caps: bool,
    locked: Mutex<Vec<u32>>,
}

impl Keyboard for FakeXkb {
    fn names(&self) -> Option<Rmlvo> {
        let layout = Some(self.layouts.clone()).filter(|l| !l.is_empty())?;
        Some(Rmlvo {
            layout,
            ..Rmlvo::default()
        })
    }

    fn names_or_default(&self) -> Option<Rmlvo> {
        Some(self.names().unwrap_or_default())
    }

    fn group(&self) -> Option<u32> {
        Some(self.group)
    }

    fn caps_on(&self) -> bool {
        self.caps
    }

    fn lock_group(&self, group: u32) -> bool {
        self.locked.lock().unwrap().push(group);
        true
    }

    fn compile(&self, names: &Rmlvo) -> Option<Keymap> {
        names.layout.chars().next().map(letter)
    }
}

/// An EIS keyboard typing as `map` in group 0, once said when it is there, with Caps Lock on.
struct FakeFront(Option<Arc<Keymap>>);

impl Front for FakeFront {
    fn read(&self) -> Option<(Arc<Keymap>, u32)> {
        Some((self.0.clone()?, 0))
    }

    fn caps_on(&self) -> bool {
        true
    }
}

/// An EIS keyboard whose key 24 types `c`, as it says itself.
fn eis(c: char) -> Arc<dyn Front> {
    Arc::new(FakeFront(Some(Arc::new(letter(c)))))
}

/// A keymap whose key 24 types `c`.
fn letter(c: char) -> Keymap {
    let upper = c.to_ascii_uppercase();
    keymap(vec![(24, vec![group(Kind::Alpha, &[sym(c), sym(upper)])])])
}

/// The id of layout `layout`.
fn id(layout: &str) -> LayoutId {
    let chars = &TABLE.as_ref().unwrap().name_chars;
    Name::new(layout, "", chars).unwrap().id()
}

/// The fakes one source reads through.
struct Rig {
    desk: Arc<FakeDesk>,
    xkb: Arc<FakeXkb>,
    keys: Arc<FakeKeys>,
    clock: FakeClock,
}

impl Rig {
    /// `desk` over an X server holding `SERVER`.
    fn new(desk: FakeDesk) -> Self {
        let xkb = FakeXkb {
            layouts: SERVER.into(),
            ..FakeXkb::default()
        };
        Self {
            desk: Arc::new(desk),
            xkb: Arc::new(xkb),
            keys: Arc::default(),
            clock: FakeClock::new(Mono::default()),
        }
    }

    /// The parts of a source, on Wayland when `front` is there.
    fn parts(&self, front: Option<Arc<dyn Front>>) -> Parts {
        Parts {
            desk: self.desk.clone(),
            keyboard: self.xkb.clone(),
            front,
            keys: Some(self.keys.clone()),
            clock: Arc::new(self.clock.clone()),
        }
    }

    /// The source for `desktop`, on Wayland when `front` is there.
    fn source(&self, desktop: Desktop, front: Option<Arc<dyn Front>>) -> LinuxLayouts {
        LinuxLayouts::with(desktop, self.parts(front))
    }

    fn picked(&self) -> Vec<u32> {
        self.desk.picked.lock().unwrap().clone()
    }

    fn locked(&self) -> Vec<u32> {
        self.xkb.locked.lock().unwrap().clone()
    }
}

/// KDE's desktop with its kxkbrc, `KWin` answering `pick`.
fn kde(pick: Option<bool>) -> Rig {
    Rig::new(FakeDesk {
        kxkbrc: Some(KXKBRC.into()),
        pick,
        ..FakeDesk::default()
    })
}

/// GNOME's desktop listing `ids` as XKB sources.
fn gnome(ids: &[&str]) -> Rig {
    let sources = ids.iter().map(|i| ("xkb".into(), (*i).into())).collect();
    Rig::new(FakeDesk {
        gnome: Some(sources),
        ..FakeDesk::default()
    })
}

#[test]
fn kde_picks_through_kwin_and_a_refusal_there_is_refused() {
    let yes = kde(Some(true));
    assert_eq!(yes.source(Desktop::Kde, None).request(id("fr")), Ok(()));
    assert_eq!((yes.picked(), yes.locked()), (vec![1], vec![]));
    let no = kde(Some(false));
    let refused = no.source(Desktop::Kde, None).request(id("fr"));
    assert_eq!(refused, Err(SwitchError::Refused));
    assert!(no.locked().is_empty());
}

#[test]
fn kde_without_kwin_falls_through_to_x11s_group_lock() {
    let rig = kde(None);
    assert_eq!(rig.source(Desktop::Kde, None).request(id("fr")), Ok(()));
    assert_eq!((rig.picked(), rig.locked()), (vec![1], vec![1]));
}

#[test]
fn wayland_refuses_a_pick_kwin_did_not_make() {
    let front = || -> Option<Arc<dyn Front>> { Some(eis('u')) };
    let rig = kde(None);
    let refused = rig.source(Desktop::Kde, front()).request(id("fr"));
    assert_eq!(refused, Err(SwitchError::Refused));
    let other = Rig::new(FakeDesk::default());
    let on_other = other.source(Desktop::Other, front()).request(id("fr"));
    assert_eq!(on_other, Err(SwitchError::Refused));
    assert!(rig.locked().is_empty() && other.locked().is_empty());
    let yes = kde(Some(true));
    assert_eq!(yes.source(Desktop::Kde, front()).request(id("fr")), Ok(()));
}

#[test]
fn a_layout_not_listed_is_not_installed() {
    let source = kde(Some(true)).source(Desktop::Kde, None);
    assert_eq!(source.request(id("de")), Err(SwitchError::NotInstalled));
}

#[test]
fn the_desktops_list_falls_back_to_the_x_servers_names() {
    let server = vec![id("us"), id("fr")];
    let silent = Rig::new(FakeDesk::default());
    for desktop in [Desktop::Gnome, Desktop::Kde, Desktop::Other] {
        assert_eq!(silent.source(desktop, None).installed(), server);
    }
    let no_xkb = Rig::new(FakeDesk {
        gnome: Some(vec![("ibus".into(), "anthy".into())]),
        ..FakeDesk::default()
    });
    assert_eq!(no_xkb.source(Desktop::Gnome, None).installed(), server);
    let own = gnome(&["fr", "ara+azerty"]).source(Desktop::Gnome, None);
    let azerty = Name::new("ara", "azerty", &TABLE.as_ref().unwrap().name_chars);
    assert_eq!(own.installed(), [id("fr"), azerty.unwrap().id()]);
}

#[test]
fn the_list_is_read_once_in_its_time_and_again_after_it() {
    let rig = gnome(&["us", "fr"]);
    let source = rig.source(Desktop::Gnome, None);
    for _ in 0..3 {
        assert_eq!(source.installed().len(), 2);
    }
    assert_eq!(rig.desk.reads.load(Ordering::SeqCst), 1);
    let keep = TABLE.as_ref().unwrap().limits.list_ms;
    rig.clock.advance(Duration::from_millis(keep));
    source.installed();
    assert_eq!(rig.desk.reads.load(Ordering::SeqCst), 2);
}

#[test]
fn the_layout_in_front_is_the_servers_group_or_the_one_eis_types_like() {
    let rig = gnome(&["us", "fr"]);
    assert_eq!(
        rig.source(Desktop::Gnome, None).foreground(),
        Some(id("us"))
    );
    let wayland = kde(None).source(Desktop::Kde, Some(eis('f')));
    assert_eq!(wayland.foreground(), Some(id("fr")));
    assert!(wayland.caps_on(), "Caps Lock is the EIS keyboard's");
    assert!(!rig.source(Desktop::Gnome, None).caps_on());
}

mod known;
mod switch;
