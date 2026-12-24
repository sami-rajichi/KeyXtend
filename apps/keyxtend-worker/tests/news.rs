//! The news job as a program over real pipes: a local server that speaks no TLS is told as no connection, so no test
//! leaves this PC, it ends at goodbye, and fails a broken frame with one line.

#![allow(clippy::unwrap_used, reason = "a failed setup should fail the test")]

use kx_ipc::{
    CLEAN_EXIT, NEWS_BYTES, NEWS_JOB, NewsAsk, NewsFault, NewsReply, REFUSED_EXIT, STALL_S,
};
use std::borrow::Cow;
use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::process::{Child, Command, Stdio};

/// The worker program Cargo built for these tests.
const WORKER: &str = env!("CARGO_BIN_EXE_keyxtend-worker");

/// The news job, over pipes.
fn news_job() -> Child {
    let mut job = Command::new(WORKER);
    job.arg(NEWS_JOB)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    job.spawn().unwrap()
}

/// The port of a local server that closes each connection at once, until the test program ends.
fn rude_server() -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || listener.incoming().for_each(drop));
    port
}

#[test]
fn the_news_job_tells_a_server_without_tls_as_no_connection_until_bye() {
    let look = NewsAsk::Look {
        id: 3,
        url: Cow::Owned(format!("https://localhost:{}/newest.json", rude_server())),
        max_bytes: *NEWS_BYTES.end(),
        stall_s: *STALL_S.start(),
    };
    let mut job = news_job();
    look.write(job.stdin.as_mut().unwrap()).unwrap();
    let told = NewsReply::read(job.stdout.as_mut().unwrap());
    NewsAsk::Bye.write(job.stdin.as_mut().unwrap()).unwrap();
    let out = job.wait_with_output().unwrap();
    let fault = NewsFault::Net;
    assert_eq!(told, Ok(NewsReply::Failed { id: 3, fault }));
    let clean = out.status.code() == Some(i32::from(CLEAN_EXIT));
    assert!(clean, "{:?} {:?}", out.status, out.stderr);
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
}

#[test]
fn the_news_job_fails_a_broken_frame_with_one_line() {
    let mut job = news_job();
    let input = job.stdin.take().unwrap();
    { input }.write_all(b"not a frame at all").unwrap();
    let out = job.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(i32::from(REFUSED_EXIT)));
    assert_eq!(out.stdout, b"");
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(
        text.lines().count() == 1 && text.ends_with('\n'),
        "{text:?}"
    );
}
