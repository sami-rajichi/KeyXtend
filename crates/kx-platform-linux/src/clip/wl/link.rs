//! One connection to the compositor: the seat, the data-control manager and the seat's data device. The events keep
//! what they tell in `State`, for the one thread that owns the connection.

use super::super::Table;
use kx_module_api::ports::ClipError;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;
use std::io::ErrorKind;
use std::os::fd::{BorrowedFd, OwnedFd};
use wayland_client::backend::{ObjectId, WaylandError};
use wayland_client::protocol::{wl_registry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self as device, ExtDataControlDeviceV1 as Device},
    ext_data_control_manager_v1::ExtDataControlManagerV1 as Manager,
    ext_data_control_offer_v1::{self as offer, ExtDataControlOfferV1 as Offer},
    ext_data_control_source_v1::{self as source, ExtDataControlSourceV1 as Source},
};

/// A copy on offer: its object and the mime names it offers.
pub(super) struct Sel {
    pub(super) offer: Offer,
    pub(super) mimes: Vec<String>,
}

/// What the events told, kept for the thread.
pub(super) struct State {
    t: &'static Table,
    seat: Option<WlSeat>,
    manager: Option<Manager>,
    pub(super) device: Option<Device>,
    /// Offers introduced but not yet named the selection, with their names so far.
    pending: Vec<(ObjectId, Vec<String>)>,
    /// The copy on the clipboard now; `None` when it was cleared.
    pub(super) now: Option<Sel>,
    /// Whether `now` changed since the thread last looked.
    pub(super) fresh: bool,
    /// The device ended, so the connection is no use.
    pub(super) gone: bool,
    /// What other apps asked a source of ours for: the source, a mime name and the pipe to fill.
    pub(super) asked: Vec<(ObjectId, String, OwnedFd)>,
    /// Sources of ours that another copy replaced.
    pub(super) cancelled: Vec<ObjectId>,
}

/// The connection, its queue and the state its events keep.
pub(super) struct Link {
    pub(super) conn: Connection,
    pub(super) queue: EventQueue<State>,
    pub(super) state: State,
}

impl Link {
    /// Connects to the compositor and binds the seat's data device, whose first event names the copy now.
    ///
    /// # Errors
    /// `Refused` without a compositor, a seat or data control.
    pub(super) fn open(t: &'static Table) -> Result<Self, ClipError> {
        let conn = Connection::connect_to_env().map_err(|_| ClipError::Refused)?;
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        conn.display().get_registry(&qh, ());
        let mut state = State::new(t);
        queue
            .roundtrip(&mut state)
            .map_err(|_| ClipError::Refused)?;
        let (Some(seat), Some(manager)) = (&state.seat, &state.manager) else {
            return Err(ClipError::Refused);
        };
        state.device = Some(manager.get_data_device(seat, &qh, ()));
        queue
            .roundtrip(&mut state)
            .map_err(|_| ClipError::Refused)?;
        Ok(Self { conn, queue, state })
    }

    /// A new source of ours, once the manager is bound.
    pub(super) fn source(&self) -> Option<Source> {
        let qh = self.queue.handle();
        Some(self.state.manager.as_ref()?.create_data_source(&qh, ()))
    }

    /// Dispatches what came, then waits for the compositor or `wake`; true when `wake` is ready.
    ///
    /// # Errors
    /// `Refused` when the connection broke.
    pub(super) fn wait(&mut self, wake: BorrowedFd<'_>) -> Result<bool, ClipError> {
        let broke = |_| ClipError::Refused;
        self.queue
            .dispatch_pending(&mut self.state)
            .map_err(broke)?;
        self.queue.flush().map_err(|_| ClipError::Refused)?;
        let Some(guard) = self.queue.prepare_read() else {
            return Ok(false);
        };
        let [server, woken] = {
            let socket = guard.connection_fd();
            let mut fds = [
                PollFd::new(&socket, PollFlags::IN),
                PollFd::new(&wake, PollFlags::IN),
            ];
            match poll(&mut fds, None) {
                Ok(_) | Err(Errno::INTR) => {}
                Err(_) => return Err(ClipError::Refused),
            }
            fds.map(|fd| !fd.revents().is_empty())
        };
        if server {
            guard.read().or_else(|e| match e {
                WaylandError::Io(io) if io.kind() == ErrorKind::WouldBlock => Ok(0),
                _ => Err(ClipError::Refused),
            })?;
            self.queue
                .dispatch_pending(&mut self.state)
                .map_err(broke)?;
        }
        Ok(woken)
    }
}

impl State {
    /// No object bound yet.
    const fn new(t: &'static Table) -> Self {
        Self {
            t,
            seat: None,
            manager: None,
            device: None,
            pending: Vec::new(),
            now: None,
            fresh: false,
            gone: false,
            asked: Vec::new(),
            cancelled: Vec::new(),
        }
    }

    /// `offer` becomes the copy now, the last one destroyed, as the protocol asks.
    fn select(&mut self, offer: Option<Offer>) {
        let id = offer.as_ref().map(Proxy::id);
        let mimes = id.and_then(|id| self.take(&id)).unwrap_or_default();
        if let Some(old) = self.now.take() {
            old.offer.destroy();
        }
        self.now = offer.map(|offer| Sel { offer, mimes });
        self.fresh = true;
    }

    /// The names offer `id` gave, no longer pending.
    fn take(&mut self, id: &ObjectId) -> Option<Vec<String>> {
        let at = self.pending.iter().position(|(o, _)| o == id)?;
        Some(self.pending.swap_remove(at).1)
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        else {
            return;
        };
        let w = &state.t.wayland;
        if interface == WlSeat::interface().name && state.seat.is_none() {
            state.seat = Some(registry.bind(name, version.min(w.seat), qh, ()));
        } else if interface == Manager::interface().name {
            state.manager = Some(registry.bind(name, version.min(w.manager), qh, ()));
        }
    }
}

impl Dispatch<Device, ()> for State {
    fn event(
        state: &mut Self,
        _: &Device,
        event: device::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            device::Event::DataOffer { id } => state.pending.push((id.id(), Vec::new())),
            device::Event::Selection { id } => state.select(id),
            device::Event::PrimarySelection { id: Some(offer) } => {
                state.take(&offer.id());
                offer.destroy();
            }
            device::Event::Finished => state.gone = true,
            _ => {}
        }
    }

    event_created_child!(State, Device, [device::EVT_DATA_OFFER_OPCODE => (Offer, ())]);
}

impl Dispatch<Offer, ()> for State {
    fn event(
        state: &mut Self,
        offer: &Offer,
        event: offer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let offer::Event::Offer { mime_type } = event else {
            return;
        };
        let most = state.t.wayland.most_mimes;
        let id = offer.id();
        if let Some((_, names)) = state.pending.iter_mut().find(|(o, _)| *o == id)
            && names.len() < most
        {
            names.push(mime_type);
        }
    }
}

impl Dispatch<Source, ()> for State {
    fn event(
        state: &mut Self,
        src: &Source,
        event: source::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            source::Event::Send { mime_type, fd } => state.asked.push((src.id(), mime_type, fd)),
            source::Event::Cancelled => state.cancelled.push(src.id()),
            _ => {}
        }
    }
}

/// The seat and the manager send nothing we use.
macro_rules! silent {
    ($($iface:ty),*) => {$(
        impl Dispatch<$iface, ()> for State {
            fn event(_: &mut Self, _: &$iface, _: <$iface as Proxy>::Event, (): &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}

silent!(WlSeat, Manager);
