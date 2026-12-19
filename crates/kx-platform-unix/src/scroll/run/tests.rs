use super::*;
use std::cell::RefCell;

/// The keyboard near the bottom of a 1280 × 800 screen.
const KB: Rect = Rect {
    x: 200,
    y: 500,
    w: 880,
    h: 290,
};
const SCREEN: Rect = Rect {
    x: 0,
    y: 0,
    w: 1280,
    h: 800,
};
const EDGE: u32 = 8;
/// Lines enough for one notch.
const NOTCH: f64 = 3.0;
const WHEEL: Wheel = Wheel {
    lines: NOTCH,
    most: 10,
    back_px: 2,
};
const APP: Found = Found { id: 7, ours: false };
const BOARD: Found = Found { id: 9, ours: true };
/// The pad, on the keyboard.
const PAD: Point = Point { x: 900, y: 700 };

/// A turn as the desk was asked for it.
type Turned = (Point, Point, Dir, u32);

/// A desk with one app behind the keyboard.
struct Fake {
    pointer: Option<Pointer>,
    at: Option<Found>,
    paging: Option<u32>,
    entry: Option<Entry>,
    gone: bool,
    refuses: bool,
    turns: RefCell<Vec<Turned>>,
}

impl Default for Fake {
    /// The pointer on the pad, which it reached over the keyboard's top edge.
    fn default() -> Self {
        let pointer = Pointer {
            at: PAD,
            pressed: false,
            on: Some(BOARD),
        };
        let entry = Entry {
            at: Point { x: 640, y: 501 },
            keyboard: KB,
        };
        Self {
            pointer: Some(pointer),
            at: Some(APP),
            paging: None,
            entry: Some(entry),
            gone: false,
            refuses: false,
            turns: RefCell::default(),
        }
    }
}

impl Desk for Fake {
    fn pointer(&self) -> Option<Pointer> {
        self.pointer
    }

    fn window(&self, _: Point) -> Option<Found> {
        self.at
    }

    fn paging(&self) -> Option<u32> {
        self.paging
    }

    fn entry(&self) -> Option<Entry> {
        self.entry
    }

    fn screens(&self) -> Vec<Screen> {
        vec![Screen {
            rect: SCREEN,
            dpi: 96,
            primary: true,
        }]
    }

    fn bounds(&self, id: u32) -> Option<Rect> {
        (id == APP.id).then_some(SCREEN)
    }

    fn shows(&self, _: u32) -> bool {
        !self.gone
    }

    fn turn(&self, from: Point, to: Point, dir: Dir, notches: u32) -> bool {
        self.turns.borrow_mut().push((from, to, dir, notches));
        !self.refuses
    }
}

fn run(desk: Fake) -> Run<Fake> {
    let config = ScrollConfig {
        check_ms: 300,
        read_ms: 300,
        edge_px: EDGE,
    };
    Run::new(desk, config, WHEEL)
}

/// The pointer at `at` on `on`.
fn pointer(at: Point, on: Found) -> Pointer {
    Pointer {
        at,
        pressed: false,
        on: Some(on),
    }
}

#[test]
fn from_the_pad_it_aims_just_past_the_edge_the_pointer_came_over() {
    let mut r = run(Fake::default());
    let aim = r.aim().unwrap();
    assert_eq!(aim.at, Point { x: 640, y: 492 });
    assert_eq!((aim.on_pointer, aim.ours), (false, false));
    assert_eq!((aim.id, aim.area), (TargetId::new(7), Some(SCREEN)));
    assert!(r.alive(&aim));
}

#[test]
fn a_last_place_already_outside_the_keyboard_is_the_aim_itself() {
    let at = Point { x: 300, y: 120 };
    let entry = Some(Entry { at, keyboard: KB });
    let desk = Fake {
        entry,
        ..Fake::default()
    };
    assert_eq!(run(desk).aim().unwrap().at, at);
}

#[test]
fn off_our_windows_it_aims_at_the_pointer() {
    let at = Point { x: 30, y: 40 };
    let desk = Fake {
        pointer: Some(pointer(at, APP)),
        ..Fake::default()
    };
    let aim = run(desk).aim().unwrap();
    assert_eq!((aim.at, aim.on_pointer), (at, true));
}

#[test]
fn a_window_x11_cannot_name_is_a_target_with_no_box_that_never_closes() {
    let desk = Fake {
        at: None,
        gone: true,
        ..Fake::default()
    };
    let mut r = run(desk);
    let aim = r.aim().unwrap();
    assert_eq!((aim.id, aim.area), (TargetId::new(0), None));
    assert!(r.alive(&aim));
}

#[test]
fn our_open_list_wins_and_is_ours() {
    let desk = Fake {
        paging: Some(5),
        entry: None,
        ..Fake::default()
    };
    let aim = run(desk).aim().unwrap();
    assert!(aim.ours && !aim.on_pointer);
    assert_eq!(aim.id, TargetId::new(5));
}

#[test]
fn with_no_entry_no_room_or_our_own_window_there_it_has_no_target() {
    let nowhere = Entry {
        at: Point { x: 5, y: 5 },
        keyboard: SCREEN,
    };
    let none = Fake {
        entry: None,
        ..Fake::default()
    };
    let full = Fake {
        entry: Some(nowhere),
        ..Fake::default()
    };
    let ours = Fake {
        at: Some(BOARD),
        ..Fake::default()
    };
    for desk in [none, full, ours] {
        assert_eq!(run(desk).aim(), Err(ScrollError::NoTarget));
    }
    let dumb = Fake {
        pointer: None,
        ..Fake::default()
    };
    assert_eq!(run(dumb).aim(), Err(ScrollError::Refused));
}

#[test]
fn a_whole_notch_goes_to_the_target_from_where_the_pointer_is() {
    let mut r = run(Fake::default());
    let aim = r.aim().unwrap();
    assert_eq!(r.turn(&aim, Dir::Down, NOTCH / 2.0), Ok(()));
    assert!(r.desk.turns.borrow().is_empty(), "half a notch waits");
    assert_eq!(r.turn(&aim, Dir::Down, NOTCH / 2.0), Ok(()));
    assert_eq!(*r.desk.turns.borrow(), [(PAD, aim.at, Dir::Down, 1)]);
}

#[test]
fn over_the_app_itself_the_pointer_goes_nowhere() {
    let (was, now) = (Point { x: 30, y: 40 }, Point { x: 60, y: 70 });
    let desk = Fake {
        pointer: Some(pointer(was, APP)),
        ..Fake::default()
    };
    let mut r = run(desk);
    let aim = r.aim().unwrap();
    r.desk.pointer = Some(pointer(now, APP));
    assert_eq!(r.turn(&aim, Dir::Up, NOTCH), Ok(()));
    assert_eq!(*r.desk.turns.borrow(), [(now, now, Dir::Up, 1)]);
    r.desk.pointer = Some(pointer(PAD, BOARD));
    assert_eq!(r.turn(&aim, Dir::Up, NOTCH), Err(ScrollError::Refused));
    assert_eq!(
        r.desk.turns.borrow().len(),
        1,
        "back on ours it waits for a new aim"
    );
}

#[test]
fn nothing_turns_while_a_button_is_down_or_once_the_system_refuses() {
    let mut r = run(Fake::default());
    let aim = r.aim().unwrap();
    r.desk.pointer = Some(Pointer {
        pressed: true,
        ..r.desk.pointer.unwrap()
    });
    assert_eq!(r.turn(&aim, Dir::Down, NOTCH), Err(ScrollError::Refused));
    assert!(r.desk.turns.borrow().is_empty());
    r.desk.pointer = Some(pointer(PAD, BOARD));
    r.desk.refuses = true;
    assert_eq!(r.turn(&aim, Dir::Down, NOTCH), Err(ScrollError::Refused));
}

#[test]
fn a_target_that_closed_is_not_alive_and_its_reach_is_never_known() {
    let mut r = run(Fake::default());
    let aim = r.aim().unwrap();
    assert_eq!(r.reach(&aim, Dir::Down), Reach::Unknown);
    r.desk.gone = true;
    assert!(!r.alive(&aim));
}
