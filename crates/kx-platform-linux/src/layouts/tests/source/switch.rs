//! GNOME's switch through the source over fake ports: one press of its binding for the second or the last source, never
//! X11's group lock, our prediction for a quick second click, the group in front on X11, and a refusal for the rest.

use super::super::gnome::{backward, board, forward, xkb};
use super::{FakeDesk, FakeFront, FakeXkb, Front, LinuxLayouts, Rig, SERVER, TABLE, id, letter};
use crate::Desktop;
use crate::inject::{Op, Route};
use crate::keymap::{Keymap, Now};
use kx_module_api::ports::{InjectError, LayoutSource, SwitchError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Our own keyboard over left Super, left Shift and Space, keeping each plan it is given.
pub(super) struct FakeKeys {
    map: Arc<Keymap>,
    sent: Mutex<Vec<Vec<Op>>>,
}

impl Default for FakeKeys {
    fn default() -> Self {
        Self {
            map: Arc::new(board(true)),
            sent: Mutex::default(),
        }
    }
}

impl Route for FakeKeys {
    fn read(&self) -> Option<(Arc<Keymap>, Now)> {
        Some((Arc::clone(&self.map), Now { group: 0, mix: 0 }))
    }

    fn spare(&self) -> Option<u8> {
        None
    }

    fn send(&self, plan: &[Op]) -> Result<(), InjectError> {
        self.sent.lock().unwrap().push(plan.to_vec());
        Ok(())
    }
}

/// GNOME listing `sources`, last used in `mru`'s order.
fn rig(sources: &[&str], mru: &[&str]) -> Rig {
    Rig::new(FakeDesk {
        gnome: Some(xkb(sources)),
        mru: Mutex::new(Some(xkb(mru))),
        ..FakeDesk::default()
    })
}

/// An EIS keyboard, as on Wayland.
fn eis() -> Arc<dyn Front> {
    Arc::new(FakeFront(Arc::new(letter('u'))))
}

impl Rig {
    fn sent(&self) -> Vec<Vec<Op>> {
        self.keys.sent.lock().unwrap().clone()
    }
}

#[test]
fn gnome_presses_forward_for_the_second_source_and_backward_for_the_last() {
    for front in [None, Some(eis())] {
        let all = ["us", "fr", "ara"];
        let fwd = rig(&all, &all);
        assert_eq!(
            fwd.source(Desktop::Gnome, front.clone()).request(id("fr")),
            Ok(())
        );
        let back = rig(&all, &all);
        assert_eq!(
            back.source(Desktop::Gnome, front.clone())
                .request(id("ara")),
            Ok(())
        );
        let here = rig(&all, &all);
        assert_eq!(here.source(Desktop::Gnome, front).request(id("us")), Ok(()));
        assert_eq!(
            (fwd.sent(), back.sent()),
            (vec![forward()], vec![backward()])
        );
        assert!(here.sent().is_empty(), "the layout in front takes no press");
        assert!(
            fwd.locked().is_empty() && back.locked().is_empty(),
            "Mutter undoes a group lock"
        );
    }
}

#[test]
fn gnome_refuses_a_source_one_press_cannot_reach_sending_nothing() {
    let all = ["us", "fr", "ara", "de"];
    let far = rig(&all, &all);
    let source = far.source(Desktop::Gnome, Some(eis()));
    assert_eq!(source.request(id("ara")), Err(SwitchError::Refused));
    assert!(far.sent().is_empty());
    let keyless = rig(&all, &all);
    let mut parts = keyless.parts(Some(eis()));
    parts.keys = None;
    let source = LinuxLayouts::with(Desktop::Gnome, parts);
    assert_eq!(source.request(id("fr")), Err(SwitchError::Refused));
}

#[test]
fn gnome_without_its_sources_refuses_and_never_locks_the_group() {
    let silent = Rig::new(FakeDesk::default());
    let refused = silent.source(Desktop::Gnome, None).request(id("fr"));
    assert_eq!(refused, Err(SwitchError::Refused));
    assert!(silent.sent().is_empty() && silent.locked().is_empty());
}

#[test]
fn on_wayland_the_shells_order_names_the_layout_in_front() {
    let unread = Rig::new(FakeDesk {
        gnome: Some(xkb(&["fr", "us"])),
        ..FakeDesk::default()
    });
    assert_eq!(
        unread.source(Desktop::Gnome, Some(eis())).foreground(),
        Some(id("fr"))
    );
    let used = rig(&["us", "fr", "ara"], &["ara", "us"]);
    assert_eq!(
        used.source(Desktop::Gnome, Some(eis())).foreground(),
        Some(id("ara"))
    );
}

#[test]
fn a_quick_second_click_plans_from_our_own_press_until_the_shell_writes() {
    let all = ["us", "fr", "ara"];
    let quick = rig(&all, &all);
    let source = quick.source(Desktop::Gnome, Some(eis()));
    assert_eq!(source.request(id("fr")), Ok(()));
    assert_eq!(source.foreground(), Some(id("fr")));
    assert_eq!(source.request(id("ara")), Ok(()));
    assert_eq!(quick.sent(), [forward(), backward()]);
    *quick.desk.mru.lock().unwrap() = Some(xkb(&["ara", "fr", "us"]));
    assert_eq!(source.foreground(), Some(id("ara")));
    let lost = rig(&all, &all);
    let source = lost.source(Desktop::Gnome, Some(eis()));
    assert_eq!(source.request(id("fr")), Ok(()));
    let mru_ms = TABLE.as_ref().unwrap().limits.mru_ms;
    lost.clock.advance(Duration::from_millis(mru_ms));
    assert_eq!(
        source.foreground(),
        Some(id("us")),
        "a press the shell never took ends"
    );
}

#[test]
fn on_x11_the_servers_group_is_in_front_ahead_of_the_shells_order() {
    let all = ["us", "fr", "ara"];
    let mut on_fr = rig(&all, &all);
    let xkb = FakeXkb {
        layouts: SERVER.into(),
        group: 1,
        ..FakeXkb::default()
    };
    on_fr.xkb = Arc::new(xkb);
    let source = on_fr.source(Desktop::Gnome, None);
    assert_eq!(source.foreground(), Some(id("fr")));
    assert_eq!(source.request(id("us")), Ok(()));
    assert_eq!(on_fr.sent(), [forward()]);
}
