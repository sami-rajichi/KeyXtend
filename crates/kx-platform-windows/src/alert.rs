//! Windows' own message box, for a start whose windows cannot come up (ADR-0122): it needs no Qt, font or file of ours.

use kx_platform::ui::{Alert, AlertText, UiError};
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_OK, MB_RIGHT, MB_RTLREADING, MB_SETFOREGROUND, MB_TOPMOST, MESSAGEBOX_STYLE,
    MessageBoxW,
};
use windows::core::PCWSTR;

use crate::{last_refused, sysui, wide};

/// The message box of Windows.
#[derive(Clone, Copy, Debug, Default)]
pub struct WinAlert;

impl Alert for WinAlert {
    fn language(&self) -> String {
        sysui::ui_language()
    }

    #[allow(unsafe_code, reason = "Shows one message box.")]
    fn show(&self, said: &AlertText) -> Result<(), UiError> {
        let (title, text) = (wide(&said.title), wide(&said.text));
        // SAFETY: both texts end in a null and live until the call returns, as the box closes; it has no owner window.
        let answer = unsafe {
            MessageBoxW(
                None,
                PCWSTR(text.as_ptr()),
                PCWSTR(title.as_ptr()),
                style(said.rtl),
            )
        };
        if answer.0 == 0 {
            return Err(last_refused());
        }
        Ok(())
    }
}

/// One OK button and the warning sign, in front of every window, as a person with no keyboard cannot look for it; an
/// `rtl` text reads and stands from the right.
fn style(rtl: bool) -> MESSAGEBOX_STYLE {
    let plain = MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST;
    if rtl {
        plain | MB_RTLREADING | MB_RIGHT
    } else {
        plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Never `show`: it would open a box on the owner's screen and wait for a click.

    #[test]
    fn the_box_comes_in_front_and_only_arabic_reads_from_the_right() {
        for (rtl, name) in [(false, "left"), (true, "right")] {
            let style = style(rtl);
            assert!(style.contains(MB_TOPMOST | MB_SETFOREGROUND | MB_ICONWARNING));
            assert_eq!(style.contains(MB_RTLREADING), rtl, "{name}");
            assert_eq!(style.contains(MB_RIGHT), rtl, "{name}");
        }
    }

    #[test]
    fn the_buttons_language_is_a_bcp_47_tag() {
        let tag = WinAlert.language();
        assert!(
            tag.split('-')
                .next()
                .is_some_and(|l| (2..=3).contains(&l.len())),
            "{tag}"
        );
    }
}
