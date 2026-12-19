//! `LinuxLayouts`: the layout source over the desktop's list, the keyboard's state and xkbcommon's keymaps (P15). The
//! list is kept for the table's time; the pick goes through `KWin` on KDE, GNOME's own switch binding on GNOME, else
//! X11's group lock, never on another Wayland desktop.

use super::fresh::lock;
use super::gnome::Predicted;
use super::names::{from_gnome, from_kxkbrc, in_front, split};
use super::ports::{Desk, Front, Keyboard};
use super::{Name, TABLE, Table, key_chars};
use crate::Desktop;
use crate::inject::Route;
use crate::keycodes::KEYCODES;
use crate::keymap::{self, Keymap, Rmlvo};
use crate::wayland::InFront;
use kx_module_api::ports::{KeyChars, LangFacts, LayoutId, LayoutSource, Scan, SwitchError};
use kx_module_api::{Clock, Mono};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Where the list of layouts came from, each layout at its place there.
#[derive(Clone)]
enum Listed {
    /// KDE's kxkbrc, in `KWin`'s order.
    Kde(Vec<Option<Name>>),
    /// GNOME's XKB input sources.
    Gnome(Vec<Name>),
    /// The X server's XKB names, each at its group.
    X11(Vec<Option<Name>>),
}

impl Listed {
    /// Each layout once, in order.
    fn names(&self) -> Vec<Name> {
        let all: Vec<&Name> = match self {
            Self::Kde(list) | Self::X11(list) => list.iter().flatten().collect(),
            Self::Gnome(list) => list.iter().collect(),
        };
        let mut once: Vec<Name> = Vec::with_capacity(all.len());
        for name in all {
            if !once.contains(name) {
                once.push(name.clone());
            }
        }
        once
    }
}

/// What a source reads through: the desktop, the X server's keyboard, the EIS keyboard on Wayland, where GNOME's
/// switch binding is pressed (`XTest` on X11, EIS on Wayland), and the clock.
pub(crate) struct Parts {
    pub desk: Arc<dyn Desk>,
    pub keyboard: Arc<dyn Keyboard>,
    pub front: Option<Arc<dyn Front>>,
    pub keys: Option<Arc<dyn Route>>,
    pub clock: Arc<dyn Clock>,
}

/// The layout source on Linux for one desktop.
pub struct LinuxLayouts {
    desktop: Desktop,
    parts: Parts,
    /// Each layout's keymap, compiled once.
    maps: Mutex<BTreeMap<Rmlvo, Arc<Keymap>>>,
    /// The list read last, and when.
    listed: Mutex<Option<(Mono, Listed)>>,
    /// The GNOME order our last switch predicts.
    predicted: Mutex<Option<Predicted>>,
    /// A refused GNOME switch was logged.
    told: AtomicBool,
}

impl LinuxLayouts {
    /// The source for `desktop` over `parts`.
    pub(crate) fn with(desktop: Desktop, parts: Parts) -> Self {
        Self {
            desktop,
            parts,
            maps: Mutex::default(),
            listed: Mutex::default(),
            predicted: Mutex::default(),
            told: AtomicBool::new(false),
        }
    }

    /// The listed layout the EIS keyboard's group types as, compared by keys, as Wayland names no layout.
    fn eis_front(&self, front: &dyn Front) -> Option<LayoutId> {
        let t = TABLE.as_ref()?;
        let (map, group) = front.read()?;
        let names = self.listed(t).names();
        let same = |n: &Name| {
            self.keymap(n)
                .is_some_and(|alone| map.types_like(group, &alone, 0))
        };
        in_front(&names, group, same).map(Name::id)
    }

    /// The user's layouts, read again once the table's time has passed since the last read.
    fn listed(&self, t: &'static Table) -> Listed {
        let now = self.parts.clock.now();
        let keep = Duration::from_millis(t.limits.list_ms);
        let mut kept = lock(&self.listed);
        if let Some((_, list)) = kept
            .as_ref()
            .filter(|(at, _)| now.saturating_since(*at) < keep)
        {
            return list.clone();
        }
        let list = self.read_listed(t);
        *kept = Some((now, list.clone()));
        list
    }

    /// The user's layouts: the desktop's own list, else the X server's names.
    fn read_listed(&self, t: &'static Table) -> Listed {
        let desk = &self.parts.desk;
        let own = match self.desktop {
            Desktop::Gnome => desk
                .gnome_sources(t)
                .map(|s| from_gnome(&s, t))
                .filter(|n| !n.is_empty())
                .map(Listed::Gnome),
            Desktop::Kde => desk
                .kxkbrc(t)
                .and_then(|text| from_kxkbrc(&text, t))
                .map(Listed::Kde),
            Desktop::Other => None,
        };
        let server = || self.parts.keyboard.names().map(|n| split(&n, t));
        own.unwrap_or_else(|| Listed::X11(server().unwrap_or_default()))
    }

    /// The installed layout `id`.
    fn find(&self, id: LayoutId) -> Option<Name> {
        let t = TABLE.as_ref()?;
        self.listed(t).names().into_iter().find(|n| n.id() == id)
    }

    /// The keymap of `name` alone, with the server's rules, model and options, compiled once.
    fn keymap(&self, name: &Name) -> Option<Arc<Keymap>> {
        let keyboard = &self.parts.keyboard;
        let names = name.alone(&keyboard.names_or_default()?);
        let mut maps = lock(&self.maps);
        if let Some(map) = maps.get(&names) {
            return Some(Arc::clone(map));
        }
        let map = Arc::new(keyboard.compile(&names)?);
        maps.insert(names, Arc::clone(&map));
        Some(map)
    }

    /// The layout at the X server's group in its names; `None` on Wayland or without them.
    fn x11_front(&self, t: &Table) -> Option<Name> {
        if self.parts.front.is_some() {
            return None;
        }
        let keyboard = &self.parts.keyboard;
        let names = split(&keyboard.names()?, t);
        let group = usize::try_from(keyboard.group()?).ok()?;
        names.get(group)?.clone()
    }

    /// Locks the X server to `name`'s group in its names.
    fn lock_group(&self, t: &Table, name: &Name) -> Result<(), SwitchError> {
        let keyboard = &self.parts.keyboard;
        let names = keyboard.names().ok_or(SwitchError::Refused)?;
        let at = split(&names, t)
            .iter()
            .position(|n| n.as_ref() == Some(name));
        let group = at
            .and_then(|g| u32::try_from(g).ok())
            .ok_or(SwitchError::Refused)?;
        if keyboard.lock_group(group) {
            Ok(())
        } else {
            Err(SwitchError::Refused)
        }
    }
}

impl InFront for LinuxLayouts {
    fn group_in(&self, map: &Keymap) -> Option<u32> {
        let front = self.foreground()?;
        let names = self.listed(TABLE.as_ref()?).names();
        let at = names.iter().position(|n| n.id() == front)?;
        let alone = self.keymap(names.get(at)?)?;
        let same = |&group: &u32| map.types_like(group, &alone, 0);
        // Its own place first, as two layouts may type alike.
        let own = u32::try_from(at).ok().filter(|g| map.layouts().contains(g));
        own.into_iter().chain(map.layouts()).find(same)
    }
}

impl LayoutSource for LinuxLayouts {
    fn installed(&self) -> Vec<LayoutId> {
        let Some(t) = TABLE.as_ref() else {
            return Vec::new();
        };
        self.listed(t).names().iter().map(Name::id).collect()
    }

    /// On X11 the server's group, which GNOME locks at once; on Wayland the desktop's own word, as GNOME before 49 and
    /// KDE say no group over EIS; else the layout the EIS keyboard types as.
    fn foreground(&self) -> Option<LayoutId> {
        let t = TABLE.as_ref()?;
        let own = || match self.desktop {
            Desktop::Gnome => self.gnome_front(),
            Desktop::Kde => self.kde_front(t),
            Desktop::Other => None,
        };
        match &self.parts.front {
            Some(front) => own().or_else(|| self.eis_front(front.as_ref())),
            None => self.x11_front(t).map(|n| n.id()).or_else(own),
        }
    }

    fn keys(&self, layout: LayoutId, scans: &[Scan]) -> Vec<KeyChars> {
        let map = self.find(layout).and_then(|n| self.keymap(&n));
        let (Some(map), Some(codes)) = (map, KEYCODES.as_ref()) else {
            return vec![KeyChars::default(); scans.len()];
        };
        scans
            .iter()
            .map(|&s| key_chars(&map, codes.x11(s), 0))
            .collect()
    }

    fn facts(&self, layout: LayoutId) -> LangFacts {
        let found = TABLE.as_ref().zip(self.find(layout));
        found.map(|(t, n)| t.facts(&n)).unwrap_or_default()
    }

    fn caps_on(&self) -> bool {
        match &self.parts.front {
            Some(front) => front.caps_on(),
            None => self.parts.keyboard.caps_on(),
        }
    }

    fn types_any(&self, layout: LayoutId, key: Scan, held: &[Scan]) -> bool {
        let map = self.find(layout).and_then(|n| self.keymap(&n));
        let (Some(map), Some(codes), Some(t)) = (map, KEYCODES.as_ref(), keymap::TABLE.as_ref())
        else {
            return false;
        };
        let held: Vec<u8> = held.iter().filter_map(|&h| codes.x11(h)).collect();
        codes
            .x11(key)
            .is_some_and(|code| super::types_any(&map, code, 0, &held, &t.keys))
    }

    fn request(&self, layout: LayoutId) -> Result<(), SwitchError> {
        let t = TABLE.as_ref().ok_or(SwitchError::NotInstalled)?;
        let listed = self.listed(t);
        let name = listed.names().into_iter().find(|n| n.id() == layout);
        let name = name.ok_or(SwitchError::NotInstalled)?;
        if let Some(picked) = self.kde_pick(t, &listed, &name) {
            return picked;
        }
        // Mutter undoes an X11 group lock at once, so GNOME switches only through its own binding.
        if self.desktop == Desktop::Gnome {
            return self.gnome_pick(t, &name);
        }
        // Another Wayland desktop lets no app switch, and Xwayland's group lock reaches only X11 apps.
        if self.parts.front.is_some() {
            return Err(SwitchError::Refused);
        }
        self.lock_group(t, &name)
    }
}

mod gnome;
mod kde;
#[cfg(target_os = "linux")]
mod linux;
