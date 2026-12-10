//! The chip lane's freed room: the ui tells prediction how many chips the hidden top-bar parts free, as it
//! starts and whenever prediction asks, so a module that starts later still hears it.

use crate::{FakeFace, Rig};
use kx_module_api::Bus;
use kx_module_api::ports::{ChipRoom, ChipRoomAsk};
use kx_test_support::host::{FakeCore, FakeHost};
use kx_ui::{BarPart, MANIFEST, UiSettings};
use std::sync::{Arc, Mutex};

#[test]
fn the_ui_tells_the_room_as_it_starts_and_answers_each_ask() {
    let rig = Rig::new();
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let rooms = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&rooms);
    let _ear = bus
        .subscribe(move |e: &ChipRoom| seen.lock().unwrap().push(e.extra))
        .unwrap();
    let _subs = rig.hub.listen(&bus).unwrap();
    let mut settings = UiSettings::from_defaults().unwrap();
    settings.bar_hide = vec![BarPart::Mode, BarPart::WordMenu, BarPart::Sizes];
    let mut host = FakeHost::new(&MANIFEST);
    rig.hub
        .attach(settings, Arc::new(FakeFace::default()), host.handle());
    assert_eq!(std::mem::take(&mut *rooms.lock().unwrap()), [2]);
    bus.publish(&ChipRoomAsk).unwrap();
    assert_eq!(*rooms.lock().unwrap(), [2], "a later module hears it too");
}
