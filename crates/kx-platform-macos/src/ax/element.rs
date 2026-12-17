//! One accessibility element of another app, and the calls that read it. No text read here is logged or kept.
#![allow(
    unsafe_code,
    reason = "The accessibility calls have no binding here; each call says why it is sound."
)]

use super::Table;
use kx_module_api::ports::FieldError;
use objc2_core_foundation::{CFRange, CFRetained, CFString, CFType};
use std::ffi::c_void;
use std::ptr::{NonNull, null_mut};
use std::time::Duration;

/// The status of a call that worked (AXError.h).
const DONE: i32 = 0;
/// The kind of an `AXValue` that holds a range (AXValue.h, `kAXValueTypeCFRange`).
const RANGE: u32 = 4;

// AXUIElement.h, AXValue.h and, for the last, Carbon's CarbonEventsCore.h. The elements and values are Core Foundation
// objects of types of their own.
#[link(name = "ApplicationServices", kind = "framework")]
#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateSystemWide() -> Option<NonNull<CFType>>;
    fn AXUIElementCreateApplication(pid: i32) -> Option<NonNull<CFType>>;
    fn AXUIElementSetMessagingTimeout(element: &CFType, seconds: f32) -> i32;
    fn AXUIElementGetPid(element: &CFType, pid: *mut i32) -> i32;
    fn AXUIElementIsAttributeSettable(element: &CFType, name: &CFString, can: *mut u8) -> i32;
    fn AXUIElementSetAttributeValue(element: &CFType, name: &CFString, value: &CFType) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: &CFType,
        name: &CFString,
        value: *mut *mut CFType,
    ) -> i32;
    fn AXUIElementCopyParameterizedAttributeValue(
        element: &CFType,
        name: &CFString,
        parameter: &CFType,
        value: *mut *mut CFType,
    ) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> Option<NonNull<CFType>>;
    fn AXValueGetValue(value: &CFType, kind: u32, out: *mut c_void) -> u8;
    fn AXValueGetTypeID() -> usize;
    fn IsSecureEventInputEnabled() -> u8;
}

/// Whether some app took the keyboard for a password, so nothing of its text may be read.
pub(crate) fn secure_input() -> bool {
    // SAFETY: the call takes nothing and gives a `Boolean`.
    unsafe { IsSecureEventInputEnabled() != 0 }
}

/// Sets how long every later call of this process waits for an app's answer.
pub(crate) fn set_wait(wait: Duration) {
    let Some(all) = Element::system() else {
        return;
    };
    // SAFETY: the element is alive, and the time a plain number.
    unsafe { AXUIElementSetMessagingTimeout(&all.0, wait.as_secs_f32()) };
}

/// One element of an app, or the app or the whole system itself. It has no `Debug`, as describing one asks its app.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Element(CFRetained<CFType>);

impl Element {
    /// The element `made` names, which the caller got to keep.
    fn kept(made: Option<NonNull<CFType>>) -> Option<Self> {
        // SAFETY: every caller passes what a call named `Create` or `Copy` gave, so one count on it is ours.
        made.map(|el| Self(unsafe { CFRetained::from_raw(el) }))
    }

    /// The whole system, which knows the element in focus.
    pub(crate) fn system() -> Option<Self> {
        // SAFETY: the call takes nothing.
        Self::kept(unsafe { AXUIElementCreateSystemWide() })
    }

    /// The app that runs as process `pid`.
    pub(crate) fn app(pid: i32) -> Option<Self> {
        // SAFETY: any number is taken; one of no process gives an element whose calls fail.
        Self::kept(unsafe { AXUIElementCreateApplication(pid) })
    }

    /// The object itself, for the observer's calls.
    pub(super) fn object(&self) -> &CFType {
        &self.0
    }

    /// The process it shows in; no app is asked.
    pub(crate) fn pid(&self) -> Option<i32> {
        let mut pid = 0;
        // SAFETY: the element is alive and the out pointer names a live local.
        let code = unsafe { AXUIElementGetPid(&self.0, &raw mut pid) };
        (code == DONE).then_some(pid)
    }

    /// The value of attribute `name`; `None` when the element has none.
    pub(crate) fn get(
        &self,
        t: &Table,
        name: &str,
    ) -> Result<Option<CFRetained<CFType>>, FieldError> {
        let mut value = null_mut();
        let name = CFString::from_str(name);
        // SAFETY: the element and the name are alive, and the out pointer names a live local.
        let code = unsafe { AXUIElementCopyAttributeValue(&self.0, &name, &raw mut value) };
        answer(t, code, value)
    }

    /// The element attribute `name` holds.
    pub(crate) fn element(&self, t: &Table, name: &str) -> Result<Option<Self>, FieldError> {
        Ok(self.get(t, name)?.map(Self))
    }

    /// The text attribute `name` holds; `None` for anything else.
    pub(crate) fn text(&self, t: &Table, name: &str) -> Result<Option<String>, FieldError> {
        Ok(self.get(t, name)?.and_then(|v| string(&v)))
    }

    /// Whether attribute `name` can be written, as in a box the user can type in.
    pub(crate) fn writes(&self, name: &str) -> bool {
        let (mut can, name) = (0, CFString::from_str(name));
        // SAFETY: the element and the name are alive, and the out pointer names a live local.
        let code = unsafe { AXUIElementIsAttributeSettable(&self.0, &name, &raw mut can) };
        code == DONE && can != 0
    }

    /// Writes `value` to attribute `name`; an app that does not know it says no, which is no fault.
    pub(super) fn set(&self, name: &str, value: &CFType) {
        let name = CFString::from_str(name);
        // SAFETY: the element, the name and the value are alive for the call.
        unsafe { AXUIElementSetAttributeValue(&self.0, &name, value) };
    }

    /// The range attribute `name` holds, where it starts and how long it is; `None` for anything else.
    pub(crate) fn range(
        &self,
        t: &Table,
        name: &str,
    ) -> Result<Option<(usize, usize)>, FieldError> {
        let Some(value) = self.get(t, name)? else {
            return Ok(None);
        };
        // SAFETY: the call takes nothing and gives the type's number.
        let kind = unsafe { AXValueGetTypeID() };
        if objc2_core_foundation::CFGetTypeID(Some(&value)) != kind {
            return Ok(None);
        }
        let mut range = CFRange::new(0, 0);
        // SAFETY: the value is an `AXValue`, as checked above, and `range` is the live local its kind asks for.
        let read = unsafe { AXValueGetValue(&value, RANGE, (&raw mut range).cast()) };
        let place = |n| usize::try_from(n).ok();
        let found = place(range.location).zip(place(range.length));
        Ok(found.filter(|_| read != 0))
    }

    /// The text from `start` on, `len` UTF-16 units long; `None` when the element does not give parts of its text.
    pub(crate) fn part(
        &self,
        t: &Table,
        start: usize,
        len: usize,
    ) -> Result<Option<String>, FieldError> {
        let place = |n| isize::try_from(n).unwrap_or(isize::MAX);
        let range = CFRange::new(place(start), place(len));
        // SAFETY: `range` is a live local of the kind named, and the value copies it.
        let range = Self::kept(unsafe { AXValueCreate(RANGE, (&raw const range).cast()) });
        let Some(range) = range else {
            return Ok(None);
        };
        let (mut value, name) = (null_mut(), CFString::from_str(&t.names.text));
        // SAFETY: the element, the name and the range are alive, and the out pointer names a live local.
        let code = unsafe {
            AXUIElementCopyParameterizedAttributeValue(&self.0, &name, &range.0, &raw mut value)
        };
        Ok(answer(t, code, value)?.and_then(|v| string(&v)))
    }
}

/// The text in `value`, when it is a string.
fn string(value: &CFType) -> Option<String> {
    value.downcast_ref::<CFString>().map(ToString::to_string)
}

/// What a copy call answered: its value, none, or why not.
fn answer(
    t: &Table,
    code: i32,
    value: *mut CFType,
) -> Result<Option<CFRetained<CFType>>, FieldError> {
    if code == DONE {
        // SAFETY: a copy call that worked gives null or an object with one count that is ours.
        return Ok(NonNull::new(value).map(|v| unsafe { CFRetained::from_raw(v) }));
    }
    if t.codes.none.contains(&code) {
        return Ok(None);
    }
    let late = t.codes.late.contains(&code);
    Err(if late {
        FieldError::TimedOut
    } else {
        FieldError::Refused
    })
}
