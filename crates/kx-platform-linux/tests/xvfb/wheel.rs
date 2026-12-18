//! Scrolling another app's window from our keyboard: the wheel turns where the pointer came from, and the pointer is
//! back on the keyboard afterwards.

use super::rig::{Display, Guarded, guarded, me, other};
use kx_module_api::ports::{
    Aim, Dir, Point, Rect, ScrollConfig, ScrollError, ScrollRun, ScrollTarget,
};
use kx_platform::ui::{Watched, WindowGuard};
use kx_platform_linux::scroll::LinuxScroll;
use std::time::{Duration, Instant};
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ConfigureWindowAux, ConnectionExt as _, EventMask, Window,
};

/// How long the watch may take to note an entry.
const DEADLINE: Duration = Duration::from_secs(10);
/// Enough aims for a wrong note to show itself.
const AIMS: usize = 200;
/// X11's button for the wheel turning down.
const WHEEL_DOWN: u8 = 5;
/// Lines enough for one notch.
const NOTCH: f64 = 3.0;
/// The app fills the top of the display, the keyboard lies under it.
const APP: [u32; 4] = [0, 0, 600, 300];
const KB: [u32; 4] = [0, 300, 600, 150];
/// Where the pointer comes onto the keyboard, and the pad it goes to.
const ENTRY: Point = Point { x: 300, y: 301 };
const PAD: Point = Point { x: 500, y: 400 };
const CONFIG: ScrollConfig = ScrollConfig {
    check_ms: 300,
    read_ms: 300,
    edge_px: 8,
};

impl Display {
    /// Moves and sizes `win` to `[x, y, w, h]`.
    fn place(&self, win: Window, [x, y, w, h]: [u32; 4]) {
        let at = |v: u32| i32::try_from(v).unwrap();
        let aux = ConfigureWindowAux::new()
            .x(at(x))
            .y(at(y))
            .width(w)
            .height(h);
        self.conn
            .configure_window(win, &aux)
            .unwrap()
            .check()
            .unwrap();
    }

    /// Puts the pointer at `p`.
    fn point(&self, p: Point) {
        let at = |v| i16::try_from(v).unwrap();
        let moved = self
            .conn
            .warp_pointer(0u32, self.root, 0, 0, 0, 0, at(p.x), at(p.y));
        moved.unwrap().check().unwrap();
    }

    /// Where the pointer is.
    fn pointer(&self) -> Point {
        let now = self.conn.query_pointer(self.root).unwrap().reply().unwrap();
        Point {
            x: now.root_x.into(),
            y: now.root_y.into(),
        }
    }
}

/// The run's target once `want` holds of it.
fn aimed(run: &mut dyn ScrollRun, want: impl Fn(&Aim) -> bool) -> Aim {
    let until = Instant::now() + DEADLINE;
    loop {
        match run.aim() {
            Ok(aim) if want(&aim) => return aim,
            got => assert!(Instant::now() < until, "the last aim: {got:?}"),
        }
    }
}

/// An editor over our keyboard, whose clicks the test hears.
fn editor_and_keyboard(d: &Display) -> (Window, Window) {
    let (app, kb) = (
        d.window("an editor", other()),
        d.free_window("kx-keyboard", me()),
    );
    d.place(app, APP);
    d.place(kb, KB);
    let presses = ChangeWindowAttributesAux::new().event_mask(EventMask::BUTTON_PRESS);
    let heard = d.conn.change_window_attributes(app, &presses);
    heard.unwrap().check().unwrap();
    (app, kb)
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_wheel_turns_where_the_pointer_came_from_and_the_pointer_comes_back() {
    let (d, _turn) = Display::open();
    let (app, kb) = editor_and_keyboard(&d);
    let Guarded { guard, entries } = guarded();
    assert_eq!(guard.guard_own(&[], None), Ok(1));
    d.point(Point { x: 300, y: 100 });
    assert_eq!(guard.watch_entries("kx-keyboard"), Ok(Watched::Held));
    let shadow = d.atom("_GTK_FRAME_EXTENTS");
    d.put(app, shadow, AtomEnum::CARDINAL, &[10, 20, 5, 15]);
    let mut run = LinuxScroll::x11(entries).open(CONFIG).unwrap();
    let over = run.aim().unwrap();
    assert_eq!((over.on_pointer, over.id.get()), (true, app.into()));
    let seen = Rect {
        x: 10,
        y: 5,
        w: 570,
        h: 280,
    };
    assert_eq!(over.area, Some(seen), "the app's shadow is left out");
    d.point(ENTRY);
    d.point(PAD);
    let there = Point { x: 300, y: 292 };
    let aim = aimed(&mut *run, |a| !a.on_pointer);
    assert_eq!((aim.at, aim.id.get()), (there, app.into()));
    assert_eq!(run.turn(&aim, Dir::Down, NOTCH), Ok(()));
    let press = d.wait_for(|e| matches!(e, Event::ButtonPress(_)));
    let Some(Event::ButtonPress(b)) = press else {
        panic!("the app heard no wheel");
    };
    assert_eq!(
        (b.event, b.detail, b.event_x, b.event_y),
        (app, WHEEL_DOWN, 300, 292)
    );
    assert_eq!(d.pointer(), PAD, "the pointer is back");
    let way_back = (0..AIMS).find(|_| run.aim().map(|a| a.at) != Ok(there));
    assert_eq!(way_back, None, "our own way back is no entry");
    guard.unwatch_entries("kx-keyboard");
    assert_eq!(run.aim().map(|a| a.at), Err(ScrollError::NoTarget));
    d.gone(&[app, kb]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_that_draws_nothing_is_no_target_to_outline() {
    let (d, _turn) = Display::open();
    let unseen = d.unseen_window();
    d.place(unseen, APP);
    d.point(Point { x: 300, y: 100 });
    let mut run = LinuxScroll::x11(guarded().entries).open(CONFIG).unwrap();
    let aim = run.aim().unwrap();
    assert_eq!((aim.on_pointer, aim.id.get(), aim.area), (true, 0, None));
    d.gone(&[unseen]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn our_open_list_is_the_target_while_it_shows() {
    let (d, _turn) = Display::open();
    let (list, kb) = (
        d.free_window("kx-list", me()),
        d.free_window("kx-keyboard", me()),
    );
    d.place(list, APP);
    d.place(kb, KB);
    let Guarded { guard, entries } = guarded();
    assert_eq!(guard.mark_pages("kx-list"), Ok(()));
    d.point(PAD);
    let mut run = LinuxScroll::x11(entries).open(CONFIG).unwrap();
    let aim = run.aim().unwrap();
    assert!(aim.ours && aim.id.get() == u64::from(list), "{aim:?}");
    d.gone(&[list]);
    assert_eq!(run.aim().map(|a| a.at), Err(ScrollError::NoTarget));
    d.gone(&[kb]);
}
