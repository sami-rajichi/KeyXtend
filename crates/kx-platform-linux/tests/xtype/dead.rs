//! A dead key on a live X server: the keyboard's clicks on ^, e and Space, as the core sends them on GNOME's French
//! group, reach the app as `dead_circumflex`, `e` and `space`, which the stock Compose table makes "ê" and a space.

use crate::rig::{Desk, Heard};
use kx_module_api::Redacted;
use kx_module_api::ports::{InputInjector, Scan, TextRoute};
use kx_platform_linux::inject::X11Injector;
use x11rb::protocol::xkb::{ConnectionExt as _, Group, ID};
use x11rb::protocol::xproto::ModMask;
use xkbcommon::xkb::{self, Keysym, compose};

/// GNOME's keymap with French in front: its sources, then the Latin layout it adds for shortcuts.
const GNOME: &str = "us,fr,ara,us";
const FRENCH: u8 = 1;
/// The board's ^, E and Space keys (PC scan codes).
const CIRCUMFLEX: Scan = Scan::new(0x1A);
const E: Scan = Scan::new(0x12);
const SPACE: Scan = Scan::new(0x39);
/// The bits of a core key event's state that hold the XKB group, and their place.
const GROUP_SHIFT: u16 = 13;
const GROUP_BITS: u16 = 3;
/// The real modifiers in a key event's state.
const MODS: u16 = 0xff;
/// The XKB version this client speaks, the names `setxkbmap` compiles with, and the Compose table's locale.
const XKB: (u16, u16) = (1, 0);
const RULES: &str = "evdev";
const MODEL: &str = "pc105";
const LOCALE: &str = "en_US.UTF-8";

/// Locks `d`'s server to the French group and makes `d` hear the group in each key event.
fn french(d: &Desk) {
    let used = d
        .conn
        .xkb_use_extension(XKB.0, XKB.1)
        .unwrap()
        .reply()
        .unwrap();
    assert!(used.supported, "the server has XKB");
    let none = ModMask::from(0u16);
    let lock = d.conn.xkb_latch_lock_state(
        ID::USE_CORE_KBD.into(),
        none,
        none,
        true,
        Group::from(FRENCH),
        none,
        false,
        0,
    );
    lock.unwrap().check().unwrap();
}

/// The keysyms the keys that went down in `heard` gave, read in GNOME's keymap at each event's group and modifiers.
fn keysyms(heard: &[Heard]) -> Vec<Keysym> {
    let ctx = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let flags = xkb::KEYMAP_COMPILE_NO_FLAGS;
    let map = xkb::Keymap::new_from_names(&ctx, RULES, MODEL, GNOME, "", None, flags).unwrap();
    let mut state = xkb::State::new(&map);
    let down = |h: &Heard| match h {
        Heard::Down(code, st) => Some((*code, *st)),
        _ => None,
    };
    let downs: Vec<(u8, u16)> = heard.iter().filter_map(down).collect();
    downs
        .into_iter()
        .map(|(code, st)| {
            let group = u32::from((st >> GROUP_SHIFT) & GROUP_BITS);
            state.update_mask(u32::from(st & MODS), 0, 0, 0, 0, group);
            state.key_get_one_sym(xkb::Keycode::new(code.into()))
        })
        .collect()
}

/// What the stock Compose table makes of `syms`: the text it gave, and whether a sequence still waits.
fn composed(syms: &[Keysym]) -> (String, bool) {
    let ctx = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let table =
        compose::Table::new_from_locale(&ctx, LOCALE.as_ref(), compose::COMPILE_NO_FLAGS).unwrap();
    let mut state = compose::State::new(&table, compose::STATE_NO_FLAGS);
    let mut text = String::new();
    for &sym in syms {
        state.feed(sym);
        match state.status() {
            compose::Status::Composed => {
                text.push_str(&state.utf8().unwrap_or_default());
                state.reset();
            }
            compose::Status::Nothing => {
                let unit = xkb::keysym_to_utf32(sym);
                text.extend(char::from_u32(unit).filter(|&c| c != '\0'));
            }
            compose::Status::Composing | compose::Status::Cancelled => {}
        }
    }
    (text, state.status() == compose::Status::Composing)
}

/// True once `ups` keys went up.
fn ups(ups: usize) -> impl Fn(&[Heard]) -> bool {
    move |h| h.iter().filter(|e| matches!(e, Heard::Up(_))).count() >= ups
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_dead_key_then_a_letter_then_space_types_the_accented_letter_and_a_space() {
    let (d, _turn) = Desk::open(GNOME);
    french(&d);
    let typing = || {
        let keys = X11Injector::new();
        [CIRCUMFLEX, E, SPACE].map(|k| keys.tap(k))
    };
    let (sent, heard) = d.hear(typing, ups(3));
    assert!(sent.iter().all(Result::is_ok), "{sent:?}");
    let syms = keysyms(&heard);
    let want = [Keysym::dead_circumflex, Keysym::e, Keysym::space];
    assert_eq!(syms, want, "{heard:?}");
    assert_eq!(composed(&syms), ("ê ".to_owned(), false));
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_text_with_a_letter_outside_the_keys_sends_no_dead_key() {
    let (d, _turn) = Desk::open(GNOME);
    french(&d);
    let text = Redacted::new("éàçê ".to_owned());
    let typing = || X11Injector::new().text(&text, TextRoute::Unicode);
    let (sent, heard) = d.hear(typing, ups(5));
    assert_eq!(sent, Ok(()));
    let syms = keysyms(&heard);
    assert_eq!(syms.len(), 5, "{heard:?}");
    assert_eq!(syms.last(), Some(&Keysym::space));
    let dead = Keysym::dead_grave..=Keysym::dead_greek;
    assert!(!syms.iter().any(|s| dead.contains(s)), "{syms:?}");
}
