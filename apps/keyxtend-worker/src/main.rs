//! The worker program (ADR-0004): `keyxtend-worker media --max-pixels <n>` decodes untrusted images and makes snips'
//! PNGs, `keyxtend-worker vault` seals and opens backup boxes and reads `KeePass` files, `keyxtend-worker voice` records
//! the microphone with no network, `keyxtend-worker fetch` downloads model files with no microphone (ADR-0042),
//! `keyxtend-worker speech-net` sends a dictation to a cloud service with no microphone (ADR-0047),
//! `keyxtend-worker record` records a part of the screen into a video and `keyxtend-worker pick` shows the Save and
//! folder dialogs, with no network (ADR-0056), and `keyxtend-worker news` reads which version is the newest (ADR-0111),
//! for the keyboard at normal rights, over stdin and stdout.
#![forbid(unsafe_code)]

mod args;
mod client;
mod fetch;
#[cfg(test)]
mod fixture;
mod media;
mod net;
mod news;
mod pick;
mod record;
mod riff;
mod serve;
mod stream;
mod vault;
mod voice;

use args::Job;
use kx_ipc::{Ask, CLEAN_EXIT, IpcError, REFUSED_EXIT, VaultAsk};
use kx_platform_record::LiveStudio;
use kx_platform_record::pick::LiveDialogs;
use std::fmt::Display;
use std::io;
use std::process::ExitCode;

/// The program's name, before each line it writes on stderr.
const NAME: &str = env!("CARGO_BIN_NAME");

fn main() -> ExitCode {
    #[cfg(windows)]
    private_crashes();
    match args::parse(std::env::args_os().skip(1)) {
        Ok(Job::Media { max_pixels }) => media_job(max_pixels),
        Ok(Job::Vault) => vault_job(),
        Ok(Job::Voice) => voice_job(voice::Parts::live()),
        Ok(Job::Fetch) => exit(fetch::serve(
            io::stdin(),
            &mut io::stdout().lock(),
            client::live(),
        )),
        Ok(Job::SpeechNet) => exit(net::serve(
            io::stdin(),
            &mut io::stdout().lock(),
            net::live(),
        )),
        Ok(Job::Record) => exit(record::serve(
            io::stdin(),
            &mut io::stdout().lock(),
            LiveStudio,
        )),
        #[cfg(feature = "gate")]
        Ok(Job::Played(path)) => match voice::played(&path) {
            Ok(parts) => voice_job(parts),
            Err(fault) => fail(&format!("{fault:?}")),
        },
        Ok(Job::Pick) => exit(pick::serve(
            &mut io::stdin().lock(),
            &mut io::stdout().lock(),
            &LiveDialogs,
        )),
        Ok(Job::News) => exit(news::serve(
            &mut io::stdin().lock(),
            &mut io::stdout().lock(),
            &*client::live(),
        )),
        Err(e) => fail(&e),
    }
}

/// Keeps the sound, texts and passwords of a job out of Windows' crash reports; the job runs on when Windows refuses. On
/// Linux the worker has this from the app that starts it.
#[cfg(windows)]
fn private_crashes() {
    if let Err(e) = kx_platform_record::crash::keep_private() {
        eprintln!("{NAME}: {e}");
    }
}

/// Answers draws, DIB asks and encodes on stdin and stdout until goodbye or the end of input.
fn media_job(max_pixels: u64) -> ExitCode {
    let draw = |codec, bytes: &[u8], side| media::draw(codec, bytes, side, max_pixels);
    let make = |png: &[u8], max_bytes| media::make_dib(png, max_bytes, max_pixels);
    let encode = |raw: &media::Raw<'_>| media::encode(raw, max_pixels);
    let work = |ask: Ask<'static>| media::reply(ask, draw, make, encode);
    exit(serve::answer(
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        work,
    ))
}

/// Answers vault asks on stdin and stdout until goodbye or the end of input.
fn vault_job() -> ExitCode {
    let work = |ask: VaultAsk<'static>| vault::reply(ask);
    exit(serve::answer(
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        work,
    ))
}

/// Runs dictations over `parts` from the asks on stdin, telling notes on stdout, until goodbye or the end of input.
fn voice_job(parts: voice::Parts) -> ExitCode {
    exit(voice::serve(io::stdin(), &mut io::stdout().lock(), parts))
}

/// The exit code after a job's loop.
fn exit(outcome: Result<(), IpcError>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::from(CLEAN_EXIT),
        Err(e) => fail(&e),
    }
}

/// Says why on one line of stderr, then fails.
fn fail(why: &dyn Display) -> ExitCode {
    eprintln!("{NAME}: {why}");
    ExitCode::from(REFUSED_EXIT)
}
