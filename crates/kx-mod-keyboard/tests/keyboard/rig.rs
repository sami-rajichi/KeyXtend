//! The keyboard face as the UI meets it: the module started on a fake host, its face taken from the services,
//! and the JSON it draws from.

#![allow(
    clippy::unwrap_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

use crate::host::{FakeHost, Fakes, fake, id};
use kx_mod_keyboard::{BoardSpec, Face, KeyboardModule, KeyboardSettings, MANIFEST, Pause, Ports};
use kx_module_api::ports::{
    FaceAction, FaceError, FaceReply, KeyId, KeyboardFace, KeyboardFaceKey,
};
use kx_module_api::{BusCore, HostOs, Module, ModuleCx, ServiceKey};
use kx_test_support::host::FakeCore;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

/// A redraw of the state alone.
pub const STATE: FaceReply = FaceReply {
    board: false,
    state: true,
    notice: None,
    holding: false,
};

/// Rows per page the tests' UI shows, as `[ui] page_rows` does by default.
pub const ROWS: usize = 5;

/// A redraw of the board alone.
pub const BOARD: FaceReply = FaceReply {
    board: true,
    state: false,
    notice: None,
    holding: false,
};

/// A redraw of the board and the state.
pub const BOTH: FaceReply = FaceReply {
    board: true,
    state: true,
    notice: None,
    holding: false,
};

/// The face still holds the pressed key, so the beat goes on, with nothing to redraw.
pub const HOLDING: FaceReply = FaceReply {
    board: false,
    state: false,
    notice: None,
    holding: true,
};

/// A press that typed and holds its key: the state redraws and the beat starts.
pub const HELD: FaceReply = FaceReply {
    board: false,
    state: true,
    notice: None,
    holding: true,
};

/// The system the tests' board is for: the golden files draw Windows' system key.
const HOST: HostOs = HostOs::Windows;

/// The started module, its host and fakes, and the face it provides.
pub struct Rig {
    /// The host the module last started on.
    pub host: FakeHost,
    /// The fakes behind the typing services.
    pub fakes: Fakes,
    /// The module, which keeps its face across restarts.
    pub module: KeyboardModule,
    /// The face, as the UI takes it.
    pub face: Arc<dyn KeyboardFace>,
    /// The bus the module talks on, kept across restarts as the kernel keeps its own.
    pub core: Arc<dyn BusCore>,
}

/// Starts `module` on a host over bus `core` with `change` over the defaults and `fakes` stored; returns the host and
/// the face.
fn start(
    module: &mut KeyboardModule,
    fakes: &Fakes,
    change: Option<(&str, toml::Value)>,
    core: &Arc<dyn BusCore>,
) -> (FakeHost, Arc<dyn KeyboardFace>) {
    let mut host = fake(change);
    host.core = Arc::clone(core);
    fakes.store(&mut host, None);
    host.granted = MANIFEST.capabilities.to_vec();
    module.start(&mut ModuleCx::new(&mut host)).unwrap();
    let (_, service) = &host.services[&KeyboardFaceKey::ID];
    let face = service.downcast_ref::<Arc<dyn KeyboardFace>>().unwrap();
    let face = Arc::clone(face);
    (host, face)
}

impl Rig {
    /// The module started on layouts `names`, the first shown, with `change` over the defaults.
    pub fn new(names: &[&str], change: Option<(&str, toml::Value)>) -> Self {
        Self::on(Fakes::golden(names), change)
    }

    /// The module started over `fakes`, with `change` over the defaults.
    pub fn on(fakes: Fakes, change: Option<(&str, toml::Value)>) -> Self {
        Self::on_bus(fakes, change, Arc::new(FakeCore::default()))
    }

    /// The module started over `fakes` on bus `core`, with `change` over the defaults.
    pub fn on_bus(
        fakes: Fakes,
        change: Option<(&str, toml::Value)>,
        core: Arc<dyn BusCore>,
    ) -> Self {
        let mut module = KeyboardModule::with_pause(fakes.pause.clone(), HOST);
        let (host, face) = start(&mut module, &fakes, change, &core);
        Self {
            host,
            fakes,
            module,
            face,
            core,
        }
    }

    /// Restarts the module as a settings change does, with `change` over the defaults; as in the kernel, its bus
    /// handlers go before its stop.
    pub fn restart(&mut self, change: Option<(&str, toml::Value)>) {
        self.host.held.clear();
        self.module.stop();
        let (host, face) = start(&mut self.module, &self.fakes, change, &self.core);
        self.host = host;
        self.face = face;
    }

    /// A face of board copy `spec` over this host's services, as a later version's board would be; the module keeps its
    /// own.
    pub fn reface(&mut self, spec: BoardSpec) {
        let pause: Arc<dyn Pause> = self.fakes.pause.clone();
        let cx = ModuleCx::new(&mut self.host);
        let settings = cx.settings::<KeyboardSettings>().unwrap();
        let ports = Ports::from_cx(&cx, pause).unwrap();
        self.face = Arc::new(Face::new(spec, HOST, ports, settings, cx.settings_handle()));
    }

    /// Does `action`, as the face answers it, with no state read after.
    pub fn act(&self, action: FaceAction) -> Result<FaceReply, FaceError> {
        self.face.act(action)
    }

    /// Does key `action`, then reads the state when the reply redraws anything, as the app does after a key.
    fn key(&self, action: FaceAction) -> Result<FaceReply, FaceError> {
        let reply = self.act(action);
        if reply.as_ref().is_ok_and(|r| r.board || r.state) {
            self.face.state_json(ROWS);
        }
        reply
    }

    /// A click on key `id`, on the language key's back part when `back`.
    pub fn click(&self, id: &str, back: bool) -> Result<FaceReply, FaceError> {
        let id = KeyId::new(id);
        self.key(FaceAction::Tap { id, back })
    }

    /// A click on key `id`.
    pub fn tap(&self, id: &str) -> Result<FaceReply, FaceError> {
        self.click(id, false)
    }

    /// Key `id` sent to the open panel, at `rows` rows per page.
    pub fn panel(&self, id: &str, rows: usize) -> Result<FaceReply, FaceError> {
        let key = KeyId::new(id);
        self.key(FaceAction::PanelKey { key, rows })
    }

    /// The pointer goes down on key `id`.
    pub fn press(&self, id: &str) -> Result<FaceReply, FaceError> {
        self.key(FaceAction::Press { id: KeyId::new(id) })
    }

    /// The hold timer ticks `ms` later.
    pub fn tick_in(&self, ms: u64) -> FaceReply {
        self.fakes.clock.advance(Duration::from_millis(ms));
        self.key(FaceAction::Tick).unwrap()
    }

    /// The pointer lets go of key `id` on it.
    pub fn let_go(&self, id: &str) -> Result<FaceReply, FaceError> {
        self.key(FaceAction::LetGo { id: KeyId::new(id) })
    }

    /// The pointer leaves the held key, or the keyboard hides.
    pub fn leave(&self) -> FaceReply {
        self.key(FaceAction::Leave).unwrap()
    }

    /// The app in front switched to golden layout `name`, and the relabel timer ran.
    pub fn switch(&self, name: &str) -> FaceReply {
        self.fakes.source.set_foreground(Some(id(name)));
        assert!(self.fakes.layouts.switch(id(name)));
        self.act(FaceAction::Relabel).unwrap()
    }

    /// The state the UI draws, an open list paged at `ROWS`.
    pub fn state(&self) -> Value {
        self.state_at(ROWS)
    }

    /// The state the UI draws, an open list paged at `rows` rows per page.
    pub fn state_at(&self, rows: usize) -> Value {
        serde_json::from_str(&self.face.state_json(rows)).unwrap()
    }

    /// The board the UI draws.
    pub fn board(&self) -> Value {
        serde_json::from_str(&self.face.board_json()).unwrap()
    }

    /// The short name the language key shows now.
    pub fn shown(&self) -> String {
        self.state()["lang"]["cur"]["short"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}
