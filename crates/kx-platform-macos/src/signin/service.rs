//! The login item's calls: `SMAppService`, looked up by name as macOS 12 and older have none.
#![allow(
    unsafe_code,
    reason = "ServiceManagement has no safe binding here; each call says why it is sound."
)]

use super::{bundled, goes, state};
use kx_platform::ui::{SignIn, SignInState, UiError};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSBundle, NSError};
use std::path::Path;

/// The code of a refusal the system gives none for.
const REFUSED: i32 = 0;

// Nothing is called by its C name; the framework only has to be loaded for the class to be found.
#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

/// The start at sign-in of the app bundle that runs now.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacSignIn;

impl SignIn for MacSignIn {
    fn offered(&self) -> bool {
        let path = NSBundle::mainBundle().bundlePath().to_string();
        bundled(Path::new(&path)) && service().is_some()
    }

    fn state(&self) -> Result<SignInState, UiError> {
        let item = needed()?;
        state(status(&item)).ok_or(UiError::Refused(REFUSED))
    }

    fn add(&self) -> Result<(), UiError> {
        let item = needed()?;
        // SAFETY: the selector takes the error's place alone and gives a `BOOL`, which the macro turns into a result.
        let done: Result<(), Retained<NSError>> =
            unsafe { msg_send![&*item, registerAndReturnError: _] };
        done.map_err(|e| refused(&e))
    }

    fn remove(&self) -> Result<(), UiError> {
        let item = needed()?;
        if !goes(status(&item)) {
            return Ok(());
        }
        // SAFETY: as `add`.
        let done: Result<(), Retained<NSError>> =
            unsafe { msg_send![&*item, unregisterAndReturnError: _] };
        done.map_err(|e| refused(&e))
    }

    fn adds_at_first(&self) -> bool {
        true
    }
}

/// The app's own login item; `None` before macOS 13.
fn service() -> Option<Retained<AnyObject>> {
    let class = AnyClass::get(c"SMAppService")?;
    // SAFETY: the class has this property since macOS 13, the version it came with; it takes nothing and gives an
    // object.
    unsafe { msg_send![class, mainAppService] }
}

/// As `service`, for a call that needs it.
fn needed() -> Result<Retained<AnyObject>, UiError> {
    service().ok_or(UiError::Refused(REFUSED))
}

/// The login item's `SMAppServiceStatus`.
fn status(item: &AnyObject) -> isize {
    // SAFETY: `status` takes nothing and gives an `NSInteger` enum.
    unsafe { msg_send![item, status] }
}

/// The system's refusal, with its code.
fn refused(e: &NSError) -> UiError {
    UiError::Refused(i32::try_from(e.code()).unwrap_or(REFUSED))
}
