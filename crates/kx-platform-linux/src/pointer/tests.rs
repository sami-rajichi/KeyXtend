use super::frame::{Framer, Raw, Seen, seen};
use super::place::{Place, Scale, Step};
use super::{TABLE, Table};
use kx_module_api::ports::{Button, Point, Rect};

fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped pointer table reads")
}

/// The kernel's numbers these tests write events with.
const SYN: u16 = 0;
const KEY: u16 = 1;
const REL: u16 = 2;
const ABS: u16 = 3;
const MSC: u16 = 4;
const BTN_LEFT: u16 = 0x110;
const BTN_SIDE: u16 = 0x113;
const REL_WHEEL: u16 = 8;

/// A `change`, or a wider ask, would make X.org take devices away and add them again, and a touchpad lose its measure.
#[test]
fn the_apply_step_asks_only_for_mice_and_the_copies_door_and_never_waits_long() {
    let apply = &table().setup.apply;
    let asks: Vec<&str> = apply.lines().filter(|l| l.contains(" trigger ")).collect();
    let [door, mice] = asks[..] else {
        panic!("{asks:?}")
    };
    assert!(door.contains("--subsystem-match=misc --sysname-match=uinput"));
    assert!(mice.contains("--subsystem-match=input --sysname-match='event*'"));
    assert!(mice.contains("--property-match=ID_INPUT_MOUSE=1"), "{mice}");
    assert!(asks.iter().all(|a| a.contains("--action=bind ")));
    assert!(apply.contains("settle --timeout="), "{apply}");
}

/// Debian builds `uinput` as a module that nothing loads, so udev would have no such device to give rights on.
#[test]
fn the_apply_step_loads_the_copies_door_first_and_never_fails_on_it_or_on_the_wait() {
    let apply = &table().setup.apply;
    let lines: Vec<&str> = apply.lines().collect();
    assert_eq!(
        lines[0],
        "{ /usr/sbin/modprobe -q uinput 2>/dev/null || :; } &&"
    );
    let wait = lines.last().unwrap();
    assert!(
        wait.starts_with("{ ") && wait.ends_with(" || :; }"),
        "{wait}"
    );
}

/// A removal takes rights back from the devices with our mark, where no other rule gives the system's own, so each line
/// that gives rights gives both.
#[test]
fn each_line_that_gives_rights_marks_its_devices() {
    let setup = &table().setup;
    let mark = |tag: &str| format!("TAG+=\"{tag}\"");
    let gives: Vec<_> = setup.lines.iter().filter(|l| l.contains("TAG+=")).collect();
    assert_eq!(gives.len(), 2);
    for line in gives {
        assert!(line.contains(&mark(&setup.tag)), "{line}");
        assert!(line.contains(&mark(&setup.rights)), "{line}");
    }
}

const fn raw(kind: u16, code: u16, value: i32) -> Raw {
    Raw { kind, code, value }
}

#[test]
fn an_event_reads_back_from_its_bytes_with_no_time() {
    let one = raw(KEY, BTN_LEFT, 1);
    assert_eq!(Raw::read(&one.bytes()), one);
    let neg = raw(REL, 1, -7);
    assert_eq!(Raw::read(&neg.bytes()), neg);
}

#[test]
fn frames_end_at_a_report_and_a_dropped_one_goes_whole() {
    let t = table();
    let mut f = Framer::default();
    assert_eq!(f.push(t, raw(REL, 0, 3)), None);
    assert_eq!(f.push(t, raw(SYN, 0, 0)), Some(vec![raw(REL, 0, 3)]));
    assert_eq!(f.push(t, raw(REL, 0, 4)), None);
    assert_eq!(f.push(t, raw(SYN, 3, 0)), None, "the kernel dropped events");
    assert_eq!(f.push(t, raw(REL, 0, 5)), None);
    assert_eq!(
        f.push(t, raw(SYN, 0, 0)),
        None,
        "the rest of the dropped frame"
    );
    assert_eq!(f.push(t, raw(KEY, BTN_LEFT, 1)), None);
    assert_eq!(f.push(t, raw(SYN, 0, 0)), Some(vec![raw(KEY, BTN_LEFT, 1)]));
}

#[test]
fn after_a_drop_a_button_the_kernel_shows_up_is_let_go_and_one_still_held_is_kept() {
    let t = table();
    let mut f = Framer::default();
    let report = raw(SYN, 0, 0);
    for r in [raw(KEY, BTN_LEFT, 1), raw(KEY, BTN_SIDE, 1), report] {
        f.push(t, r);
    }
    assert!(!f.owed());
    f.push(t, raw(SYN, 3, 0));
    f.push(t, report);
    assert!(f.owed(), "what the drop took is asked of the kernel");
    assert_eq!(f.resync(t, &[BTN_SIDE]), Some(vec![raw(KEY, BTN_LEFT, 0)]));
    assert!(!f.owed());
    f.push(t, raw(SYN, 3, 0));
    f.push(t, report);
    assert_eq!(
        f.resync(t, &[BTN_SIDE]),
        None,
        "the side button is still held"
    );
    f.push(t, raw(KEY, BTN_SIDE, 0));
    f.push(t, report);
    f.push(t, raw(SYN, 3, 0));
    f.push(t, report);
    assert_eq!(f.resync(t, &[]), None, "it went up in a frame already");
}

#[test]
fn a_frame_gives_one_move_its_buttons_and_the_rest_in_order() {
    let t = table();
    let frame = [
        raw(MSC, 4, 0x90001),
        raw(REL, 0, 3),
        raw(REL, 1, -2),
        raw(KEY, BTN_LEFT, 1),
        raw(REL, REL_WHEEL, 1),
    ];
    let want = [
        Seen::Other(frame[0]),
        Seen::Moved { dx: 3, dy: -2 },
        Seen::Button {
            button: Button::Left,
            down: true,
            raw: frame[3],
        },
        Seen::Other(frame[4]),
    ];
    assert_eq!(seen(t, &frame), want);
    assert_eq!(seen(t, &[raw(REL, 1, 5)]), [Seen::Moved { dx: 0, dy: 5 }]);
}

#[test]
fn a_tablet_frame_gives_its_place_and_other_buttons_pass() {
    let t = table();
    let frame = [raw(ABS, 0, 100), raw(ABS, 1, 200), raw(KEY, BTN_SIDE, 1)];
    let want = [
        Seen::Placed {
            x: Some(100),
            y: Some(200),
        },
        Seen::Other(frame[2]),
    ];
    assert_eq!(seen(t, &frame), want);
    let held = [raw(KEY, BTN_LEFT, 2)];
    assert_eq!(
        seen(t, &held),
        [Seen::Other(held[0])],
        "a repeat is no press"
    );
}

const SCREEN: Rect = Rect {
    x: 0,
    y: 0,
    w: 1280,
    h: 800,
};

#[test]
fn a_mouse_sums_its_moves_and_acts_by_steps_from_where_it_shows() {
    let mut p = Place::at(Point { x: 10, y: 20 });
    assert_eq!(p.moved(5, -5), Point { x: 15, y: 15 });
    assert_eq!(
        p.to(None, Point { x: 25, y: 15 }),
        Step::By { dx: 15, dy: -5 },
        "the move was held back"
    );
    assert_eq!(
        p.to(None, Point { x: 25, y: 15 }),
        Step::By { dx: 0, dy: 0 }
    );
    p.moved(-9, 1);
    p.shown();
    assert_eq!(
        p.to(None, Point { x: 6, y: 16 }),
        Step::By { dx: 0, dy: 0 },
        "a passed move shows"
    );
}

#[test]
fn a_tablet_is_scaled_onto_the_screens_both_ways() {
    let scale = Scale::new((0, 32767), (0, 32767), SCREEN);
    let mut p = Place::at(Point::default());
    let at = p.placed(Some(&scale), Some(32767), Some(0));
    assert_eq!(at, Point { x: 1279, y: 0 });
    let at = p.placed(Some(&scale), None, Some(16384));
    assert_eq!(at, Point { x: 1279, y: 400 }, "one axis keeps the other");
    assert_eq!(
        p.to(Some(&scale), Point { x: 0, y: 400 }),
        Step::To { x: 0, y: 16404 }
    );
}

#[test]
fn an_empty_range_or_screen_scales_to_its_corner() {
    let flat = Scale::new((5, 5), (0, 0), Rect::default());
    let mut p = Place::at(Point::default());
    assert_eq!(p.placed(Some(&flat), Some(5), Some(0)), Point::default());
    assert_eq!(
        p.to(Some(&flat), Point { x: 9, y: 9 }),
        Step::To { x: 5, y: 0 }
    );
}

#[test]
fn the_table_names_distinct_buttons_and_keys() {
    let t = table();
    let b = &t.buttons;
    assert!(b.left != b.right && b.right != b.middle && b.left != b.middle);
    assert!(!t.keys.is_empty() && t.devices.most > 0 && t.devices.batch > 0);
    assert_ne!(t.devices.mark.trim(), "");
}

#[test]
fn the_setup_rule_opens_mice_and_copies_but_never_a_keyboard_or_a_touchpad() {
    let s = &table().setup;
    let mice: Vec<&String> = s
        .lines
        .iter()
        .filter(|l| l.contains("ID_INPUT_MOUSE"))
        .collect();
    assert_eq!(mice.len(), 1);
    assert!(mice[0].contains(r#"ENV{ID_INPUT_KEYBOARD}!="1""#));
    assert!(mice[0].contains(r#"ENV{ID_INPUT_TOUCHPAD}!="1""#));
    assert!(s.lines.iter().any(|l| l.contains(r#"KERNEL=="uinput""#)));
    assert!(
        s.prompt.starts_with('/')
            && s.shell.starts_with('/')
            && s.run.starts_with('-')
            && s.rule.starts_with("/etc/udev/rules.d/")
    );
    // One file name in both folders, so the system's own reading takes one of them, never both.
    let name = s.rule.rsplit('/').next();
    assert!(s.packaged.starts_with("/usr/lib/udev/rules.d/"));
    assert_eq!(s.packaged.rsplit('/').next(), name);
    let h = &table().hook;
    assert!(h.watch_ms > 0 && h.watch_ms < h.stuck_ms && h.stop_ms > 0);
    assert!(h.screens_ms > 0);
}

mod acts;
mod caps;
mod edges;
mod later;
mod met;
mod sys;
