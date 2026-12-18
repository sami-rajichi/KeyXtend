//! Tests of the service's side against a stand-in that speaks `PulseAudio`'s protocol over a socket pair: what it is
//! asked for, when sound reaches it, and what a service that refuses, goes away or says nothing costs.

use super::{clip, table};
use crate::sound::Table;
use crate::sound::pulse::{Engine, Service, greet, open, real};
use kx_platform::speaker::{Fault, Os};
use pulseaudio::Client;
use pulseaudio::ClientError;
use pulseaudio::protocol::{
    self, Command, CommandReply, PlaybackStreamParams, PulseError, SourceInfo,
};
use std::io::{BufReader, Cursor, Read};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// The protocol's version the stand-in speaks.
const VERSION: u16 = protocol::MAX_VERSION;
/// The stand-in's stream, as it numbers it.
const CHANNEL: u32 = 7;
/// How long a test waits for what it expects; only a failure waits this long.
const LIMIT: Duration = Duration::from_secs(10);

/// What the stand-in saw after the greeting.
#[derive(Debug, PartialEq)]
enum Seen {
    Stream(Box<PlaybackStreamParams>),
    Paused(bool),
    Sound(Vec<u8>),
    Ended,
}

/// What a stand-in does: it refuses the stream, or lists these sources by the sink each echoes.
#[derive(Clone, Copy, Default)]
struct Way {
    refuse: bool,
    sources: &'static [Option<u32>],
}

/// Serves one client on `socket` as `way` says until it hangs up, telling `seen` each step.
fn serve(socket: UnixStream, seen: &Sender<Seen>, way: Way) -> Option<()> {
    let (mut from, mut to) = (BufReader::new(socket.try_clone().ok()?), socket);
    loop {
        let head = protocol::read_descriptor(&mut from).ok()?;
        let mut body = vec![0; usize::try_from(head.length).ok()?];
        from.read_exact(&mut body).ok()?;
        if head.channel == u32::MAX {
            let (seq, ask) = Command::read_tag_prefixed(&mut Cursor::new(&body), VERSION).ok()?;
            answer(&mut to, seq, ask, seen, way)?;
        } else {
            seen.send(Seen::Sound(body)).ok()?;
        }
    }
}

/// Answers `ask`, numbered `seq`, on `to`.
fn answer(
    to: &mut UnixStream,
    seq: u32,
    ask: Command,
    seen: &Sender<Seen>,
    way: Way,
) -> Option<()> {
    match ask {
        Command::Auth(_) => {
            let version = VERSION;
            let with = protocol::AuthReply {
                version,
                ..Default::default()
            };
            reply(to, seq, &with)
        }
        Command::SetClientName(_) => reply(to, seq, &protocol::SetClientNameReply { client_id: 1 }),
        Command::GetSourceInfoList => reply(to, seq, &sources(way)),
        Command::CreatePlaybackStream(asked) if !way.refuse => {
            let made = stream(&asked);
            seen.send(Seen::Stream(Box::new(asked))).ok()?;
            reply(to, seq, &made)
        }
        Command::CorkPlaybackStream(p) => {
            seen.send(Seen::Paused(p.cork)).ok()?;
            protocol::write_ack_message(to, seq).ok()
        }
        Command::DeletePlaybackStream(_) => {
            seen.send(Seen::Ended).ok()?;
            protocol::write_ack_message(to, seq).ok()
        }
        _ => protocol::write_error(to, seq, &PulseError::NoEntity).ok(),
    }
}

/// Sends `with` as the answer to ask `seq`.
fn reply(to: &mut UnixStream, seq: u32, with: &impl CommandReply) -> Option<()> {
    protocol::write_reply_message(to, seq, with, VERSION).ok()
}

/// The sources `way` lists.
fn sources(way: Way) -> Vec<SourceInfo> {
    let source = |echo: &Option<u32>| SourceInfo {
        monitor_of_sink_index: *echo,
        ..SourceInfo::default()
    };
    way.sources.iter().map(source).collect()
}

/// The stream a stand-in makes for `asked`.
fn stream(asked: &PlaybackStreamParams) -> protocol::CreatePlaybackStreamReply {
    protocol::CreatePlaybackStreamReply {
        channel: CHANNEL,
        requested_bytes: asked.buffer_attr.target_length,
        buffer_attr: asked.buffer_attr,
        sample_spec: asked.sample_spec,
        channel_map: asked.channel_map,
        ..Default::default()
    }
}

/// A client of a stand-in that does as `way` says, and what the stand-in sees.
fn client(way: Way) -> (Client, Receiver<Seen>) {
    let (ours, theirs) = UnixStream::pair().expect("a socket pair");
    let (told, seen) = mpsc::channel();
    thread::spawn(move || serve(theirs, &told, way));
    let client = greet(table(), ours, None).expect("the stand-in greets");
    (client, seen)
}

/// The engine over a stand-in that refuses the stream when `refuse`, and what the stand-in sees.
fn engine(refuse: bool) -> (Result<Engine, Fault>, Receiver<Seen>) {
    let (client, seen) = client(Way {
        refuse,
        ..Way::default()
    });
    (open(table(), &client), seen)
}

/// The next thing the stand-in saw.
fn next(seen: &Receiver<Seen>) -> Seen {
    seen.recv_timeout(LIMIT).expect("the stand-in sees it")
}

#[test]
fn sound_reaches_the_service_only_while_a_clip_plays() {
    let (engine, seen) = engine(false);
    let (engine, os) = (engine.expect("the stream opens"), Service(Some(table())));
    let Seen::Stream(asked) = next(&seen) else {
        panic!("the stream comes first");
    };
    assert!(asked.flags.start_corked, "it starts paused");
    assert_eq!(asked.sample_spec.sample_rate, table().rate);
    assert_eq!(asked.buffer_attr.target_length, table().buffer());

    os.start(&engine).expect("it starts");
    assert_eq!(next(&seen), Seen::Paused(false));
    let voice = os.voice(&engine, table().rate).expect("a voice");
    let samples = clip(&[10, 20, 30]);
    os.play(&voice, samples, 1.0).expect("it plays");
    assert_eq!(next(&seen), Seen::Sound(samples.to_vec()), "the clip alone");
    assert!(!os.busy(&voice));

    os.stop(&engine);
    assert_eq!(next(&seen), Seen::Paused(true));
    drop(voice);
    drop(engine);
    assert_eq!(next(&seen), Seen::Ended);
}

#[test]
fn only_a_speakers_echo_or_no_source_at_all_is_no_microphone() {
    for (sources, found) in [
        (&[][..], false),
        (&[Some(0), Some(1)], false),
        (&[Some(0), None], true),
    ] {
        let way = Way {
            sources,
            ..Way::default()
        };
        let (client, _seen) = client(way);
        assert_eq!(real(table(), &client), found, "{sources:?}");
    }
}

#[test]
fn a_service_that_refuses_the_stream_is_a_failure_with_its_code() {
    let (refused, _seen) = engine(true);
    let code = PulseError::NoEntity as i32;
    assert_eq!(refused.err(), Some(Fault::Failed(code)));
}

#[test]
fn a_service_that_went_away_is_a_loss_so_the_next_play_builds_afresh() {
    let (ours, theirs) = UnixStream::pair().expect("a socket pair");
    let (told, seen) = mpsc::channel();
    let cut = theirs.try_clone().expect("a second hold");
    let served = thread::spawn(move || serve(theirs, &told, Way::default()));
    let client = greet(table(), ours, None).expect("the stand-in greets");
    let (engine, os) = (open(table(), &client), Service(Some(table())));
    let engine = engine.expect("the stream opens");
    let voice = os.voice(&engine, table().rate).expect("a voice");
    cut.shutdown(std::net::Shutdown::Both)
        .expect("it goes away");
    let _ = served.join();
    let started = os.start(&engine);
    assert!(matches!(started, Err(Fault::Lost(_))), "{started:?}");
    let (samples, until) = (clip(&[1]), Instant::now() + LIMIT);
    while os.play(&voice, samples, 1.0).is_ok() {
        assert!(Instant::now() < until, "a play mid-typing finds out too");
        thread::yield_now();
    }
    drop(seen);
}

#[test]
fn a_silent_service_holds_the_greeting_no_longer_than_the_wait() {
    let t: &Table = Box::leak(Box::new(Table {
        wait_ms: 1,
        name: String::new(),
        role: String::new(),
        ..*table()
    }));
    // The other end stays open and says nothing.
    let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
    let greeted = greet(t, ours, None);
    assert!(matches!(
        greeted,
        Err(ClientError::Io(_) | ClientError::Protocol(_))
    ));
}
