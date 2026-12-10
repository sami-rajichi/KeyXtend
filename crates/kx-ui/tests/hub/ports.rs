//! The rig's fake ports: a hub over fresh fakes with a waker that records, and the same fakes as ports for another hub.

use crate::{Rig, TRAY_PX, main_screen};
use kx_module_api::HostOs;
use kx_module_api::ports::Point;
use kx_platform_fake::{
    FakeBackdrop, FakeEscWatch, FakeMemory, FakeOpenApps, FakeReveal, FakeScreens, FakeSpeaker,
    FakeSystemLook, FakeTray, FakeWindowGuard,
};
use kx_ui::{Hub, UiPorts, Wake};
use std::sync::{Arc, Mutex};

/// Gives `hub` a waker that records each wake, and the wakes it records.
fn recorded(hub: &Hub) -> Arc<Mutex<Vec<Wake>>> {
    let wakes = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&wakes);
    hub.set_waker(Box::new(move |w| seen.lock().unwrap().push(w)));
    wakes
}

impl Rig {
    /// A hub over fresh fakes with a waker that records, on Windows.
    pub(crate) fn new() -> Self {
        Self::on(HostOs::Windows)
    }

    /// The same hub on system `os`, whose texts and icons it shows.
    pub(crate) fn on(os: HostOs) -> Self {
        let guard = Arc::new(FakeWindowGuard::new(0));
        let screens = Arc::new(FakeScreens::new(vec![main_screen()], Point { x: 5, y: 6 }));
        let look = Arc::new(FakeSystemLook::new());
        let backdrop = Arc::new(FakeBackdrop::new());
        let tray = Arc::new(FakeTray::new(TRAY_PX));
        let memory = Arc::new(FakeMemory::new());
        let speaker = Arc::new(FakeSpeaker::new());
        let reveal = Arc::new(FakeReveal::new());
        let esc = Arc::new(FakeEscWatch::new());
        let apps = Arc::new(FakeOpenApps::default());
        let ports = UiPorts {
            guard: guard.clone(),
            screens: screens.clone(),
            look: look.clone(),
            backdrop: backdrop.clone(),
            tray: tray.clone(),
            memory: memory.clone(),
            speaker: speaker.clone(),
            reveal: reveal.clone(),
            esc: esc.clone(),
            apps: apps.clone(),
        };
        let (hub, requests) = Hub::new(ports, os).expect("the hub starts");
        let wakes = recorded(&hub);
        Self {
            hub,
            requests,
            guard,
            screens,
            look,
            backdrop,
            tray,
            memory,
            speaker,
            reveal,
            esc,
            apps,
            wakes,
        }
    }

    /// The rig's fakes as ports for another hub.
    pub(crate) fn ports(&self) -> UiPorts {
        UiPorts {
            guard: self.guard.clone(),
            screens: self.screens.clone(),
            look: self.look.clone(),
            backdrop: self.backdrop.clone(),
            tray: self.tray.clone(),
            memory: self.memory.clone(),
            speaker: self.speaker.clone(),
            reveal: self.reveal.clone(),
            esc: self.esc.clone(),
            apps: self.apps.clone(),
        }
    }
}
