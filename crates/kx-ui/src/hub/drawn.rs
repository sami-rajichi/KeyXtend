//! What the windows draw, the look and the languages of the keyboard's texts and keys, and the one rule that says a
//! wake changed it, after which each shown window drops Qt's cached graphics and the freed memory goes back (ADR-0023).

use super::{Hub, Wake};

/// What the windows draw: the look as QML reads it, the keyboard's text language and its keys' layout language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    look: String,
    texts: &'static str,
    keys: String,
}

impl Hub {
    /// What the windows draw now; reading it loads the look's fonts first, as `look_json` does.
    #[must_use]
    pub fn drawn(&self) -> Drawn {
        let look = self.look_json();
        let live = self.lock();
        Drawn {
            look,
            texts: live.texts.keyboard().lang().tag,
            keys: live.texts.layout().to_owned(),
        }
    }

    /// The give-back's one rule: true when `wake` can change what the windows draw and they now draw other than `last`,
    /// which then takes it. Only a settings, look, texts or layout wake reads it, so a key press never pays for it.
    pub fn redrawn(&self, wake: Wake, last: &mut Drawn) -> bool {
        if !matches!(
            wake,
            Wake::Settings | Wake::Look | Wake::Texts | Wake::Layout
        ) {
            return false;
        }
        let now = self.drawn();
        if *last == now {
            return false;
        }
        *last = now;
        true
    }
}
