//! A start that cannot come up says so (ADR-0122): one plain message of the system itself, since this may be the
//! person's only keyboard and none of its own windows can show. It says where the system's own keyboard is.

use kx_kernel::KERNEL;
use kx_module_api::HostOs;
use kx_platform::ui::{Alert, AlertText, Command};
use kx_ui::i18n::keys::{MODULE, START_FAILED};
use kx_ui::{I18n, os_lang};

/// How this copy ended.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// As it should: it ran until Quit, or its work was done at once.
    Well,
    /// With a failure that nobody is told of: its windows had shown, or its run is hidden.
    Failed,
    /// Its windows never came up.
    Never,
}

impl End {
    /// True when the program ends with the code of a failure.
    #[must_use]
    pub fn failed(self) -> bool {
        self != Self::Well
    }

    /// This end, of which nobody is told when the run is `hidden` (ADR-0037).
    #[must_use]
    pub fn of_run(self, hidden: bool) -> Self {
        match self {
            Self::Never if hidden => Self::Failed,
            end => end,
        }
    }
}

/// Tells the person once, through `alert` in the words of `host`, when a `shipped` copy that was to show ended and its
/// windows never came up; Quit was to show nothing. Where the system has no alert, only the log says so.
pub fn tell(end: End, command: Command, shipped: bool, alert: &dyn Alert, host: HostOs) {
    if end != End::Never || command == Command::Quit || !shipped {
        return;
    }
    if !alert.offered() {
        tracing::info!("this system shows no message of a start that failed");
        return;
    }
    if let Err(error) = alert.show(&words(&alert.language(), host)) {
        eprintln!("the message of the failed start did not show: {error}");
        tracing::warn!(%error, "the message of the failed start did not show");
    }
}

/// What the alert says on `host`, in the language closest to the system's own `tag`, as its button speaks that too.
fn words(tag: &str, host: HostOs) -> AlertText {
    let texts = I18n::new(os_lang(tag), host);
    AlertText {
        title: texts.name_of(MODULE, KERNEL.as_str()),
        text: texts.text(START_FAILED),
        rtl: texts.lang().rtl,
    }
}

#[cfg(test)]
mod tests;
