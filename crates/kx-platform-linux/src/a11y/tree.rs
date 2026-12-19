//! One connection to the accessibility bus, and what it asks an element of an app: its role and states, its text around
//! the caret and whose it is. Each call waits the connection's bound at most, and nothing here logs what it reads.

use super::facts::Facts;
use super::{Origin, TABLE, Table};
use crate::x11::lock;
use kx_module_api::ports::{FieldError, Rect, SelError};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::ErrorKind;
use std::sync::Mutex;
use std::time::Duration;
use zbus::connection::Builder;
use zbus::{Connection, DynamicType, Error, OwnedVariant, Type};

/// The bus's own name, path and interface, which every D-Bus has, and its calls for the signals a client hears and for
/// a client's process.
pub(super) const BUS: (&str, &str) = ("org.freedesktop.DBus", "/org/freedesktop/DBus");
pub(super) const MATCH: &str = "AddMatch";
const PROCESS: &str = "GetConnectionUnixProcessID";
/// The interface every D-Bus object reads its properties through.
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
/// How many bits each number of a state set holds.
const WORD: usize = 32;

/// One element of an app: the app's name on the bus, and the element's path there.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Node {
    pub app: String,
    pub path: String,
}

impl Node {
    /// A hash of it, which names it while it lives.
    pub(crate) fn id(&self) -> u64 {
        let mut hash = DefaultHasher::new();
        self.hash(&mut hash);
        hash.finish()
    }
}

/// Why an app did not answer.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// It took longer than the connection's bound.
    Late,
    /// It went, or it refused.
    Refused,
}

impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        match e {
            Error::InputOutput(e) if e.kind() == ErrorKind::TimedOut => Self::Late,
            _ => Self::Refused,
        }
    }
}

impl From<Fault> for FieldError {
    fn from(f: Fault) -> Self {
        match f {
            Fault::Late => Self::TimedOut,
            Fault::Refused => Self::Refused,
        }
    }
}

impl From<Fault> for SelError {
    fn from(f: Fault) -> Self {
        match f {
            Fault::Late => Self::TimedOut,
            Fault::Refused => Self::Refused,
        }
    }
}

/// The accessibility bus, joined.
pub(crate) struct Tree {
    pub t: &'static Table,
    pub conn: Connection,
}

impl Tree {
    /// Joins it with each call waiting `wait` at most, after it turned on the switch apps look at; `None` without the
    /// table, a session bus or an accessibility bus.
    pub(crate) fn join(wait: Duration) -> Option<Self> {
        let t = TABLE.as_ref()?;
        let conn = zbus::block_on(joined(t, wait)).ok()?;
        Some(Self { t, conn })
    }

    /// Method `member` of `node`'s `interface` with `body`.
    fn ask<B, R>(&self, node: &Node, interface: &str, member: &str, body: &B) -> Result<R, Fault>
    where
        B: serde::Serialize + DynamicType,
        R: for<'d> serde::Deserialize<'d> + Type,
    {
        let (app, path) = (node.app.as_str(), node.path.as_str());
        let call = self
            .conn
            .call_method(Some(app), path, Some(interface), member, body);
        let reply = zbus::block_on(call)?;
        Ok(reply.body().deserialize()?)
    }

    /// What `node` is.
    pub(crate) fn facts(&self, node: &Node) -> Facts {
        let e = &self.t.element;
        let role = self.ask(node, &e.interface, &e.role, &());
        let states = self.ask::<_, Vec<u32>>(node, &e.interface, &e.states, &());
        let bits = |words: Vec<u32>| {
            let each = words.iter().zip((0u32..).step_by(WORD));
            each.filter(|(_, at)| *at < u64::BITS)
                .fold(0, |all, (word, at)| all | u64::from(*word) << at)
        };
        Facts {
            role: role.ok(),
            states: states.ok().map(bits),
        }
    }

    /// True when `node`'s first characters are the marks that stand for a hidden text.
    pub(crate) fn hides(&self, node: &Node) -> bool {
        let h = &self.t.hidden;
        let shown = self.read(node, 0, i32::from(h.look));
        shown.is_ok_and(|s| h.hides(&s))
    }

    /// The text of `node` between two places, in characters.
    pub(crate) fn read(&self, node: &Node, from: i32, to: i32) -> Result<String, Fault> {
        let text = &self.t.text;
        self.ask(node, &text.interface, &text.read, &(from, to))
    }

    /// The caret's place in `node`; `None` when it has none.
    pub(crate) fn caret(&self, node: &Node) -> Result<Option<i32>, Fault> {
        let text = &self.t.text;
        let asked = (text.interface.as_str(), text.caret.as_str());
        let value: OwnedVariant = self.ask(node, PROPERTIES, "Get", &asked)?;
        let at = i32::try_from(value).map_err(|_| Fault::Refused)?;
        Ok((at >= 0).then_some(at))
    }

    /// The first selection of `node` that holds text, as its start and its end.
    pub(crate) fn selection(&self, node: &Node) -> Result<Option<(i32, i32)>, Fault> {
        let text = &self.t.text;
        let many: i32 = self.ask(node, &text.interface, &text.selections, &())?;
        if many < 1 {
            return Ok(None);
        }
        let (a, b): (i32, i32) = self.ask(node, &text.interface, &text.selection, &(0,))?;
        Ok((a != b).then_some((a.min(b), a.max(b))))
    }

    /// The box of `node`'s characters from `from` to `to`, counted from `origin`.
    pub(crate) fn span(
        &self,
        node: &Node,
        from: i32,
        to: i32,
        origin: Origin,
    ) -> Result<Rect, Fault> {
        let (text, at) = (&self.t.text, self.t.coords.of(origin));
        let (x, y, w, h) = self.ask(node, &text.interface, &text.range, &(from, to, at))?;
        Ok(Rect { x, y, w, h })
    }

    /// The box of `node`'s character at `at`, counted from `origin`.
    pub(crate) fn char(&self, node: &Node, at: i32, origin: Origin) -> Result<Rect, Fault> {
        let (text, from) = (&self.t.text, self.t.coords.of(origin));
        let (x, y, w, h) = self.ask(node, &text.interface, &text.char, &(at, from))?;
        Ok(Rect { x, y, w, h })
    }

    /// True when the app named `app` is process `me`.
    pub(crate) fn is(&self, app: &str, me: u32) -> bool {
        let ((bus, path), asked) = (BUS, (app,));
        let ask = self
            .conn
            .call_method(Some(bus), path, Some(bus), PROCESS, &asked);
        let pid = zbus::block_on(ask).and_then(|r| r.body().deserialize::<u32>());
        pid.is_ok_and(|pid| pid == me)
    }
}

/// The accessibility bus's address from the session bus, with the switch on, then a connection to it.
async fn joined(t: &Table, wait: Duration) -> zbus::Result<Connection> {
    let session = Builder::session().method_timeout(t.join()).build().await?;
    let (a, s) = (&t.address, &t.switch);
    let (bus, path) = (Some(a.bus.as_str()), a.path.as_str());
    let found = session.call_method(
        bus,
        path,
        Some(a.interface.as_str()),
        a.method.as_str(),
        &(),
    );
    let address: String = found.await?.body().deserialize()?;
    // Apps that cannot be told to speak only leave their boxes unknown.
    let on = (
        s.interface.as_str(),
        s.name.as_str(),
        zbus::Variant::from(true),
    );
    let _ = session
        .call_method(bus, path, Some(PROPERTIES), "Set", &on)
        .await;
    let _ = session.close().await;
    Builder::address(address.as_str())
        .method_timeout(wait)
        .build()
        .await
}

/// Says whether an element is ours, process `me`, keeping the last app asked, as its name never changes hands.
pub(crate) struct Mine {
    me: u32,
    whose: Mutex<Option<(String, bool)>>,
}

impl Mine {
    /// Ours: process `me`.
    pub(crate) fn new(me: u32) -> Self {
        Self {
            me,
            whose: Mutex::default(),
        }
    }

    /// True when `node` shows in our own process, asked over `tree`.
    pub(crate) fn ours(&self, tree: &Tree, node: &Node) -> bool {
        let mut whose = lock(&self.whose);
        if let Some((_, ours)) = whose.as_ref().filter(|(app, _)| *app == node.app) {
            return *ours;
        }
        let ours = tree.is(&node.app, self.me);
        *whose = Some((node.app.clone(), ours));
        ours
    }
}
