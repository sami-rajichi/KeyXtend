//! The power dialog on macOS (P15): the system's own, asked for by an Apple event and answered only by the user; nothing
//! here shuts down or confirms it. The table is tested everywhere, the send only on a Mac.

#[cfg(target_os = "macos")]
pub use mac::MacPower;

use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("power.toml");

/// The shipped table; a test proves it reads, and one that does not leaves the dialog unavailable.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The power table (`power.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    target: String,
    class: Code,
    event: Code,
    wait_s: f64,
    no_target: isize,
}

/// A four-letter code, as Apple events are named.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
struct Code(u32);

impl TryFrom<String> for Code {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let bytes = <[u8; 4]>::try_from(text.as_bytes());
        bytes
            .map(|b| Self(u32::from_be_bytes(b)))
            .map_err(|_| "an event code has four letters")
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{TABLE, Table};
    use kx_module_api::ports::{PowerDialog, PowerError};
    use objc2::rc::Retained;
    use objc2::{ClassType, msg_send};
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventSendOptions, NSString};

    /// The event's own number and transaction are the system's to pick (`AEDataModel.h`, `kAutoGenerateReturnID` and
    /// `kAnyTransactionID`).
    const ANY_RETURN: i16 = -1;
    const ANY_TRANSACTION: i32 = 0;

    /// Opens the dialog macOS shows for its power button.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct MacPower;

    impl PowerDialog for MacPower {
        fn open(&self) -> Result<(), PowerError> {
            let t = TABLE.as_ref().ok_or(PowerError::Unavailable)?;
            let sent = event(t)
                .sendEventWithOptions_timeout_error(NSAppleEventSendOptions::NoReply, t.wait_s);
            match sent {
                Ok(_) => Ok(()),
                Err(e) if e.code() == t.no_target => Err(PowerError::Unavailable),
                Err(e) => {
                    tracing::warn!(code = e.code(), "macOS refused the power dialog");
                    Err(PowerError::Failed)
                }
            }
        }
    }

    /// The table's event, addressed and not yet sent.
    fn event(t: &Table) -> Retained<NSAppleEventDescriptor> {
        let target = NSString::from_str(&t.target);
        let target = NSAppleEventDescriptor::descriptorWithBundleIdentifier(&target);
        #[allow(
            unsafe_code,
            reason = "The binding needs a crate for the two codes' names alone."
        )]
        // SAFETY: `NSAppleEventDescriptor.h` declares this class method with two `OSType`s, a descriptor, an `SInt16`
        // and an `SInt32`, and it gives a descriptor, never nil.
        unsafe {
            msg_send![
                NSAppleEventDescriptor::class(),
                appleEventWithEventClass: t.class.0,
                eventID: t.event.0,
                targetDescriptor: Some(&*target),
                returnID: ANY_RETURN,
                transactionID: ANY_TRANSACTION,
            ]
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Built and read back only: sending it would open the real dialog.
        #[test]
        fn the_event_bears_the_table_s_codes() {
            let t = TABLE.as_ref().unwrap();
            let event = event(t);
            #[allow(unsafe_code, reason = "The binding lacks the two codes' getters.")]
            // SAFETY: `NSAppleEventDescriptor.h` declares both as getters of an `OSType`.
            let codes: (u32, u32) =
                unsafe { (msg_send![&*event, eventClass], msg_send![&*event, eventID]) };
            assert_eq!(codes, (t.class.0, t.event.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_asks_for_the_dialog_and_never_for_a_call_that_acts() {
        let t = TABLE.as_ref().expect("the shipped power table reads");
        let asks = Code::try_from("rsdn".to_owned()).unwrap();
        assert_eq!(t.event, asks, "only the event that asks the user");
        assert_eq!(t.class, Code::try_from("aevt".to_owned()).unwrap());
        assert!(t.wait_s > 0.0 && !t.target.is_empty());
    }

    #[test]
    fn a_code_has_four_letters() {
        assert_eq!(Code::try_from("aevt".to_owned()), Ok(Code(0x6165_7674)));
        assert!(Code::try_from("aev".to_owned()).is_err());
        assert!(Code::try_from("aévt".to_owned()).is_err());
    }
}
