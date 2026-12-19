use super::*;
use kx_module_api::Mono;
use kx_platform_fake::FakeClock;
use x11rb::protocol::xproto::{AtomEnum, CreateWindowAux, PropMode, WindowClass};
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT};

/// Another process, as `_NET_WM_PID` names it.
const OTHER: u32 = 1;
/// Each test window's side, in pixels.
const SIDE: u16 = 10;

/// A shown top-level window of the process `pid` on this machine, in `states`, made on top of the others.
fn window(x: &X, pid: u32, states: &[u32]) -> Window {
    let id = x.conn.generate_id().unwrap();
    let (class, aux) = (WindowClass::INPUT_OUTPUT, CreateWindowAux::new());
    let made = x.conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        id,
        x.root,
        0,
        0,
        SIDE,
        SIDE,
        0,
        class,
        COPY_FROM_PARENT,
        &aux,
    );
    x.done(made).unwrap();
    let host = rustix::system::uname().nodename().to_bytes().to_vec();
    let machine = AtomEnum::WM_CLIENT_MACHINE;
    x.done(
        x.conn
            .change_property8(PropMode::REPLACE, id, machine, AtomEnum::STRING, &host),
    )
    .unwrap();
    x.put(id, x.atoms.pid, AtomEnum::CARDINAL, &[pid]).unwrap();
    x.put(id, x.atoms.state, AtomEnum::ATOM, states).unwrap();
    x.done(x.conn.map_window(id)).unwrap();
    id
}

/// The top window on the X server.
fn top(x: &X) -> Option<Window> {
    x.reply(x.conn.query_tree(x.root))
        .unwrap()
        .children
        .last()
        .copied()
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_in_a_higher_layer_is_never_fought() {
    let x = Arc::new(X::open().expect("an X server"));
    let kb = window(&x, std::process::id(), &[]);
    let theirs = window(&x, OTHER, &x.atoms.higher_states);
    let seen = Seen {
        id: kb,
        owner: None,
        spare: false,
        top: false,
    };
    let guarded = vec![seen];
    let held = Arc::new(Mutex::new(Held {
        guarded,
        ..Held::default()
    }));
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new(Mono::default()));
    lift_back(&x, &held, &clock);
    assert_eq!(
        top(&x),
        Some(theirs),
        "a full-screen window keeps its place"
    );
    x.put(theirs, x.atoms.state, AtomEnum::ATOM, &[]).unwrap();
    lift_back(&x, &held, &clock);
    assert_eq!(top(&x), Some(kb), "a window of our layer is lifted over");
    for w in [kb, theirs] {
        x.done(x.conn.destroy_window(w)).unwrap();
    }
}
