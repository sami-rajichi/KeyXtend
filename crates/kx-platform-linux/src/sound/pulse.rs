//! The sound service's side of the speaker: one connection with one stream that the mix feeds, paused while the
//! speaker rests. Each wait for the service has an end, so a hung one only costs its sounds.

use super::mix::{Mix, Voice};
use super::{TABLE, Table};
use kx_module_api::Clock;
use kx_platform::deadline;
use kx_platform::speaker::{Actor, Fault, Os, Warn};
use kx_platform::ui::{Clip, ClipId, Speaker, SpeakerConfig};
use pulseaudio::protocol::stream::{BufferAttr, StreamFlags};
use pulseaudio::protocol::{
    ChannelMap, PlaybackStreamParams, Prop, Props, PulseError, SampleFormat, SampleSpec,
};
use pulseaudio::{Client, ClientError, PlaybackSource, PlaybackStream};
use std::ffi::CString;
use std::net::Shutdown;
use std::ops::RangeInclusive;
use std::os::unix::net::UnixStream;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Instant;

/// The Linux speaker: the shared thread over the sound service, which it reaches at the first play.
#[derive(Debug)]
pub struct LinuxSpeaker(Actor);

impl LinuxSpeaker {
    /// Starts the speaker thread, timed by the platform's `clock`; nothing reaches the service before the first play.
    #[must_use]
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self(Actor::spawn(|| Service(TABLE.as_ref()), clock))
    }
}

impl Speaker for LinuxSpeaker {
    fn prepare(&self, clips: Vec<Clip>, config: SpeakerConfig) {
        self.0.prepare(clips, config);
    }

    fn play(&self, id: ClipId, gain: f32) {
        self.0.play(id, gain);
    }
}

/// The sound service as the speaker thread asks it, with the table's names and limits.
pub(super) struct Service(pub(super) Option<&'static Table>);

/// The connection's one stream and the mix it plays; dropping it ends both.
pub(super) struct Engine {
    stream: PlaybackStream,
    mix: Arc<Mix>,
    table: &'static Table,
    _line: Line,
}

/// A connection to the service. Its end shuts the socket, as the library's own thread else waits there for good, and the
/// service counts one more app each time.
pub(super) struct Line {
    client: Client,
    socket: UnixStream,
}

impl Drop for Line {
    fn drop(&mut self) {
        // One the service shut before is at its end already.
        let _ = self.socket.shutdown(Shutdown::Both);
    }
}

impl Os for Service {
    type Engine = Engine;
    /// The service mixes our stream into its default output, so no voice of ours does.
    type Master = ();
    type Voice = Voice;

    const RATES: RangeInclusive<u32> = Clip::RATES;

    fn engine(&self) -> Result<Engine, Fault> {
        let table = self.0.ok_or(Fault::Failed(PulseError::Invalid as i32))?;
        open(table, connect(table).map_err(|e| fault(&e))?)
    }

    fn master(&self, _: &Engine) -> Result<(), Fault> {
        Ok(())
    }

    fn voice(&self, engine: &Engine, rate: u32) -> Result<Voice, Fault> {
        Ok(engine.mix.voice(rate, engine.table.rate))
    }

    fn start(&self, engine: &Engine) -> Result<(), Fault> {
        finish(engine.table, engine.stream.uncork())
    }

    fn stop(&self, engine: &Engine) {
        // A service that is gone has nothing to pause; the next play finds out and builds afresh.
        let _ = finish(engine.table, engine.stream.cork());
    }

    fn play(&self, voice: &Voice, samples: &'static [u8], gain: f32) -> Result<(), Fault> {
        let gone = Fault::Lost(PulseError::ConnectionTerminated as i32);
        voice.play(samples, gain).then_some(()).ok_or(gone)
    }

    fn busy(&self, voice: &Voice) -> bool {
        voice.busy()
    }

    fn warn(&self, warn: Warn, code: Option<i32>) {
        warn.log(code);
    }
}

/// The mix as the service's stream reads it. It goes with the connection, so a play then finds the service gone.
struct Feed(Arc<Mix>);

impl Drop for Feed {
    fn drop(&mut self) {
        self.0.end();
    }
}

impl PlaybackSource for Feed {
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<usize> {
        self.0.poll(buf, cx.waker())
    }
}

/// False when this PC has no microphone: the sound service answers, and each source it lists is only a speaker's echo,
/// which the service then names the default source. Without the service, opening one tells.
pub(crate) fn mic() -> bool {
    TABLE
        .as_ref()
        .is_none_or(|t| connect(t).map_or(true, |line| real(t, &line)))
}

/// Whether the service on `line` lists a source that is no speaker's echo, or does not answer.
pub(super) fn real(t: &Table, line: &Line) -> bool {
    let sources = finish(t, line.client.list_sources());
    sources.map_or(true, |all| {
        all.iter().any(|s| s.monitor_of_sink_index.is_none())
    })
}

/// Connects to this user's sound service, each step of its greeting within the table's wait.
fn connect(t: &Table) -> Result<Line, ClientError> {
    let path = pulseaudio::socket_path_from_env().ok_or(ClientError::ServerUnavailable)?;
    let cookie = pulseaudio::cookie_path_from_env().and_then(|p| std::fs::read(p).ok());
    greet(t, UnixStream::connect(path)?, cookie)
}

/// Greets the service over `socket` with the user's `cookie`.
pub(super) fn greet(
    t: &Table,
    socket: UnixStream,
    cookie: Option<Vec<u8>>,
) -> Result<Line, ClientError> {
    socket.set_read_timeout(Some(t.wait()))?;
    socket.set_write_timeout(Some(t.wait()))?;
    let ours = socket.try_clone()?;
    let client = Client::new_unix(text(&t.name), socket, cookie)?;
    Ok(Line {
        client,
        socket: ours,
    })
}

/// Makes the stream over `line`, paused; a refused one ends the line.
pub(super) fn open(table: &'static Table, line: Line) -> Result<Engine, Fault> {
    let mix = Arc::new(Mix::default());
    let feed = Feed(Arc::clone(&mix));
    let made = line.client.create_playback_stream(params(table), feed);
    let stream = finish(table, made)?;
    Ok(Engine {
        stream,
        mix,
        table,
        _line: line,
    })
}

/// The stream we ask for: mono 16-bit at the table's rate with a short buffer, which plays from its first sample.
fn params(t: &Table) -> PlaybackStreamParams {
    let mut props = Props::new();
    props.set(Prop::MediaName, text(&t.name));
    props.set(Prop::MediaRole, text(&t.role));
    PlaybackStreamParams {
        sample_spec: SampleSpec {
            format: SampleFormat::S16Le,
            channels: 1,
            sample_rate: t.rate,
        },
        channel_map: ChannelMap::mono(),
        buffer_attr: BufferAttr {
            max_length: u32::MAX,
            target_length: t.buffer(),
            pre_buffering: super::FRAME,
            minimum_request_length: u32::MAX,
            ..BufferAttr::default()
        },
        props,
        flags: StreamFlags {
            start_corked: true,
            adjust_latency: true,
            ..StreamFlags::default()
        },
        ..PlaybackStreamParams::default()
    }
}

/// `s` as the service takes it; the table's texts hold no zero byte.
fn text(s: &str) -> CString {
    CString::new(s).unwrap_or_default()
}

/// Wakes the waiting thread.
struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs `ask` to its end on this thread; a service that says nothing within the table's wait counts as lost.
fn finish<T>(t: &Table, ask: impl Future<Output = Result<T, ClientError>>) -> Result<T, Fault> {
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let (mut cx, mut ask, until) = (Context::from_waker(&waker), pin!(ask), deadline(t.wait()));
    loop {
        if let Poll::Ready(answer) = ask.as_mut().poll(&mut cx) {
            return answer.map_err(|e| fault(&e));
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Fault::Lost(PulseError::Timeout as i32));
        }
        thread::park_timeout(left);
    }
}

/// `e` as a fault with its code: a connection that broke may come back, anything else is a failure.
fn fault(e: &ClientError) -> Fault {
    match e {
        ClientError::Disconnected => Fault::Lost(PulseError::ConnectionTerminated as i32),
        ClientError::Io(e) => Fault::Lost(e.raw_os_error().unwrap_or(PulseError::Io as i32)),
        ClientError::ServerError(e) => Fault::Failed(*e as i32),
        ClientError::ServerUnavailable => Fault::Failed(PulseError::InvalidServer as i32),
        ClientError::Protocol(_) | ClientError::UnexpectedSequenceNumber => {
            Fault::Failed(PulseError::Protocol as i32)
        }
    }
}
