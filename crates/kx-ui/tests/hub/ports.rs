//! The hub tests' fakes, as ports for a hub, and the rig: a hub over fresh fakes with a waker that records.

use crate::{Fakes, Rig, TRAY_PX, main_screen};
use kx_module_api::HostOs;
use kx_module_api::ports::Point;
use kx_platform_fake::{
    FakeBackdrop, FakeEscWatch, FakeMemory, FakeOpenApps, FakeReveal, FakeScreens, FakeSignIn,
    FakeSpeaker, FakeSystemLook, FakeTaskButton, FakeTray, FakeWindowGuard,
};
use kx_ui::{Hub, UiPorts, Wake};
use std::ops::Deref;
use std::sync::{Arc, Mutex};

/// Gives `hub` a waker that records each wake, and the wakes it records.
fn recorded(hub: &Hub) -> Arc<Mutex<Vec<Wake>>> {
    let wakes = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&wakes);
    hub.set_waker(Box::new(move |w| seen.lock().unwrap().push(w)));
    wakes
}

impl Fakes {
    /// Fresh fakes, with one screen.
    fn new() -> Self {
        Self {
            guard: Arc::new(FakeWindowGuard::new(0)),
            screens: Arc::new(FakeScreens::new(vec![main_screen()], Point { x: 5, y: 6 })),
            look: Arc::new(FakeSystemLook::new()),
            backdrop: Arc::new(FakeBackdrop::new()),
            tray: Arc::new(FakeTray::new(TRAY_PX)),
            task: Arc::new(FakeTaskButton::new()),
            memory: Arc::new(FakeMemory::new()),
            speaker: Arc::new(FakeSpeaker::new()),
            reveal: Arc::new(FakeReveal::new()),
            esc: Arc::new(FakeEscWatch::new()),
            apps: Arc::new(FakeOpenApps::default()),
            sign_in: Arc::new(FakeSignIn::new()),
        }
    }

    /// The fakes as ports for a hub.
    pub(crate) fn ports(&self) -> UiPorts {
        UiPorts {
            guard: self.guard.clone(),
            screens: self.screens.clone(),
            look: self.look.clone(),
            backdrop: self.backdrop.clone(),
            tray: self.tray.clone(),
            task: self.task.clone(),
            memory: self.memory.clone(),
            speaker: self.speaker.clone(),
            reveal: self.reveal.clone(),
            esc: self.esc.clone(),
            apps: self.apps.clone(),
            sign_in: self.sign_in.clone(),
        }
    }
}

impl Deref for Rig {
    type Target = Fakes;

    fn deref(&self) -> &Fakes {
        &self.fakes
    }
}

impl Rig {
    /// A hub over fresh fakes with a waker that records, on Windows.
    pub(crate) fn new() -> Self {
        Self::on(HostOs::Windows)
    }

    /// The same hub on system `os`, whose texts and icons it shows.
    pub(crate) fn on(os: HostOs) -> Self {
        let fakes = Fakes::new();
        let (hub, requests) = Hub::new(fakes.ports(), os).expect("the hub starts");
        Self {
            wakes: recorded(&hub),
            hub,
            requests,
            fakes,
        }
    }
}
