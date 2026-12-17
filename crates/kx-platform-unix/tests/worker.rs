//! Real worker starts, with the system's own small programs in the worker's place. They are a program of their own, as
//! a starting process holds every open file of the one that starts it for a moment, the other tests' locks too.
#![cfg(unix)]
#![allow(clippy::unwrap_used, reason = "a failed setup should fail the test")]

use kx_platform::worker::{Child, Launch, SpawnError};
use kx_platform_unix::worker::{UnixChild, UnixSpawner};
use std::io::{PipeReader, PipeWriter, Read, Write};
use std::time::Duration;

/// How long a small program may take to end.
const DEADLINE: Duration = Duration::from_secs(10);
/// A memory cap no small program meets.
const ROOM_MB: u32 = 256;

/// `program` started with `args`.
fn start(program: &str, args: &[&str]) -> (PipeWriter, PipeReader, UnixChild) {
    let args = args.iter().map(|&a| a.to_owned()).collect();
    let launch = Launch {
        args,
        memory_mb: ROOM_MB,
    };
    UnixSpawner::at(program.into()).start(&launch).unwrap()
}

/// What `script` prints in a shell that the spawner started, and its exit code.
fn shell(script: &str) -> (String, Option<u32>) {
    let (_input, mut output, mut child) = start("/bin/sh", &["-c", script]);
    let mut said = String::new();
    output.read_to_string(&mut said).unwrap();
    (said, child.code(DEADLINE))
}

#[test]
fn it_talks_over_its_pipes_and_quits_when_they_close() {
    let (mut input, mut output, mut child) = start("/bin/cat", &[]);
    assert_eq!(child.code(Duration::ZERO), None, "it runs");
    input.write_all("أهلا".as_bytes()).unwrap();
    drop(input);
    let mut said = String::new();
    output.read_to_string(&mut said).unwrap();
    assert_eq!(said, "أهلا");
    assert_eq!(child.code(DEADLINE), Some(0));
    child.end();
    assert_eq!(
        child.code(DEADLINE),
        Some(0),
        "an end after its end does nothing"
    );
}

#[test]
fn it_tells_its_exit_code_and_one_ended_by_us_as_died() {
    assert_eq!(shell("exit 3").1, Some(3));
    let (_input, _output, mut child) = start("/bin/cat", &[]);
    child.end();
    assert_eq!(child.code(DEADLINE), Some(128 + 9));
}

#[test]
fn it_gets_only_the_kept_variables() {
    let (said, _) = shell("/usr/bin/env");
    let name = |line: &str| line.split('=').next().unwrap_or_default().to_owned();
    let all: Vec<String> = said.lines().map(name).collect();
    assert!(all.iter().any(|n| n == "PATH"), "{all:?}");
    let odd = all
        .iter()
        .find(|n| n.starts_with("CARGO") || n.starts_with("LD_"));
    assert_eq!(odd, None, "cargo's variables stay with the test");
}

#[test]
fn a_program_that_is_not_there_or_not_absolute_is_missing() {
    let launch = Launch {
        args: Vec::new(),
        memory_mb: ROOM_MB,
    };
    for path in ["/no/such/program", "bin/sh", "/bin"] {
        let got = UnixSpawner::at(path.into()).start(&launch);
        assert_eq!(got.err(), Some(SpawnError::Missing), "{path}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn on_linux_it_gains_no_rights_holds_no_other_file_and_has_a_memory_cap() {
    let (rights, _) = shell("grep NoNewPrivs /proc/self/status");
    assert_eq!(rights.trim(), "NoNewPrivs:\t1");
    let kept = std::fs::File::open("/dev/null").unwrap();
    rustix::io::fcntl_setfd(&kept, rustix::io::FdFlags::empty()).unwrap();
    // `ls` looks from a process of its own, so only the files the shell was given show.
    let (files, _) = shell("ls /proc/$$/fd; true");
    drop(kept);
    assert_eq!(
        files.split_whitespace().collect::<Vec<_>>(),
        ["0", "1", "2"]
    );
    let (_input, _output, mut child) = start("/bin/cat", &[]);
    assert!(child.peak_mb().is_some_and(|mb| (1..ROOM_MB).contains(&mb)));
}

#[cfg(target_os = "linux")]
#[test]
fn on_linux_a_worker_past_its_memory_cap_fails_alone() {
    // `read` first, so the cap is in place before the shell asks for memory, as a worker waits for its first ask.
    let script = "read go; ulimit -d; x=$(head -c 64000000 /dev/zero | tr '\\0' a) && echo held";
    let args = vec!["-c".to_owned(), script.to_owned()];
    let launch = Launch {
        args,
        memory_mb: 16,
    };
    let spawner = UnixSpawner::at("/bin/sh".into());
    let (mut input, mut output, mut child) = spawner.start(&launch).unwrap();
    input.write_all(b"go\n").unwrap();
    let mut said = String::new();
    output.read_to_string(&mut said).unwrap();
    assert_eq!(
        said.trim(),
        "16384",
        "the cap in KiB, and nothing held past it"
    );
    assert_ne!(child.code(DEADLINE), Some(0));
}
