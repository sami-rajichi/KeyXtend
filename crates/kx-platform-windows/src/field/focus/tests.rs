//! The focus handler: the interfaces it answers, its last reference freeing it, calls that tell nothing for no element
//! or for our own, and a box that only says it took the focus, whose word is never taken.

use super::*;
use crate::field::box_id;
use crate::field::testedit::{CHARS, CONFIG, TestEdit, started};
use crate::field::win::WinProbe;
use crate::lock;
use crate::scroll::testwin::{WAIT, one_client};
use kx_module_api::ports::{FieldChange, FieldKind, FieldRun};
use kx_platform::field::spawn;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use windows::Win32::Foundation::E_NOINTERFACE;
use windows::Win32::UI::Accessibility::IUIAutomation;
use windows::core::{IUnknown, Interface};

/// What a test's run heard.
type Heard = Arc<Mutex<Vec<FieldChange>>>;

/// A run with an idle thread, the shared box it got, and what its `tell` heard.
fn shared() -> (Box<dyn FieldRun>, Arc<Shared>, Heard) {
    let heard = Heard::default();
    let log = Arc::clone(&heard);
    let (give, got) = mpsc::channel();
    let body = move |inbox: &Receiver<_>, shared: &Arc<Shared>, _| {
        let _ = give.send(Arc::clone(shared));
        for _job in inbox {}
    };
    let tell = Box::new(move |change| lock(&log).push(change));
    let run = spawn(CONFIG, tell, body).unwrap();
    (run, got.recv_timeout(WAIT).unwrap(), heard)
}

/// A process id Windows gives none, so every element is another program's.
const NOBODY: u32 = u32::MAX;

/// A reader over `auto` for process `me`.
fn reader(auto: &IUIAutomation, me: u32) -> WinReader {
    WinReader {
        auto: auto.clone(),
        probe: WinProbe { me },
        chars: usize::from(CHARS),
    }
}

/// A reader for our own process.
fn mine(auto: &IUIAutomation) -> WinReader {
    reader(auto, WinProbe::new().me)
}

#[test]
fn it_answers_iunknown_and_its_own_interface_and_refuses_others() {
    let (_com, auto) = started();
    let (_run, shared, _) = shared();
    let focus = handler(shared, mine(&auto));
    assert!(focus.cast::<IUnknown>().is_ok());
    assert!(
        focus
            .cast::<IUIAutomationFocusChangedEventHandler>()
            .is_ok()
    );
    let other = focus.cast::<IUIAutomationElement>().err().map(|e| e.code());
    assert_eq!(other, Some(E_NOINTERFACE));
}

#[test]
fn the_last_reference_frees_it_and_its_hold_on_the_box() {
    let (_com, auto) = started();
    let (_run, shared, _) = shared();
    let before = Arc::strong_count(&shared);
    let focus = handler(Arc::clone(&shared), mine(&auto));
    let more = focus.clone();
    let base = focus.cast::<IUnknown>().unwrap();
    assert_eq!(
        Arc::strong_count(&shared),
        before + 1,
        "the handler holds the box"
    );
    drop((focus, more));
    assert_eq!(
        Arc::strong_count(&shared),
        before + 1,
        "one reference is left"
    );
    drop(base);
    assert_eq!(Arc::strong_count(&shared), before);
}

#[test]
#[allow(unsafe_code, reason = "Calls the handler as UI Automation does.")]
fn no_element_or_one_of_our_own_tells_nothing() {
    let _one = one_client();
    let (_com, auto) = started();
    let (run, shared, heard) = shared();
    let focus = handler(shared, mine(&auto));
    let own = TestEdit::start("ours", 0);
    // SAFETY: plain calls on our live handler, with no element and then a live one.
    unsafe {
        assert!(focus.HandleFocusChangedEvent(None).is_ok());
        assert!(focus.HandleFocusChangedEvent(&own.element(&auto)).is_ok());
    }
    assert!(lock(&heard).is_empty());
    assert_eq!(run.kind(), FieldKind::None);
}

/// The hidden box never has the focus, whatever else has it on the PC that runs the test; with nothing there, or no answer,
/// the one told is unknown.
#[test]
#[allow(unsafe_code, reason = "Calls the handler as UI Automation does.")]
fn a_hidden_box_of_another_program_that_says_it_took_the_focus_is_not_the_one_told() {
    let _one = one_client();
    let (_com, auto) = started();
    let (_run, shared, heard) = shared();
    let focus = handler(shared, reader(&auto, NOBODY));
    let hidden = TestEdit::start("behind", 0);
    let el = hidden.element(&auto);
    // SAFETY: a plain call on our live handler with a live element.
    unsafe { focus.HandleFocusChangedEvent(&el) }.unwrap();
    let told = lock(&heard);
    assert_eq!(told.len(), 1, "the box Windows names is told");
    assert_ne!(told[0].box_id, box_id(&el));
}
