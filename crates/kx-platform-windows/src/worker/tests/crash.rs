//! The worker's crash reports leave its memory out: a worker that has answered once has the flag set, read from outside.

use super::*;
use kx_ipc::{Codec, Reply};
use std::borrow::Cow;
use windows::Win32::System::ErrorReporting::{WER_FAULT_REPORTING_FLAG_NOHEAP, WerGetFlags};

#[allow(unsafe_code, reason = "Reads a setting of our own child.")]
#[test]
fn a_crash_report_of_the_worker_leaves_its_memory_out() {
    let words = media();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (mut input, mut output, child) = start(&words);
    let ask = Ask::Draw {
        id: 1,
        codec: Codec::Png,
        side: 4,
        bytes: Cow::Borrowed(b"junk"),
    };
    ask.write(&mut input).unwrap();
    Reply::read(&mut output).unwrap();
    // SAFETY: our live process handle; the call only reads.
    let flags = unsafe { WerGetFlags(raw(&child.process)) }.unwrap();
    assert!(flags.contains(WER_FAULT_REPORTING_FLAG_NOHEAP), "{flags:?}");
}
