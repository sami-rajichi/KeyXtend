//! What the actor hears from the watch, the mouse and the keyboard: each look feeds the strip, a press outside hides
//! it, a release looks again, and a typed key ends the caret's Paste.

use kx_module_api::Mono;
use kx_module_api::ports::{SelKind, SelSpot};

use super::Actor;
use crate::strip::Input;

/// A click in another app, from its press until the app shows where it put the caret; its `Debug` hides every place.
#[derive(Copy, Clone, Debug)]
pub(super) struct Click {
    /// What the app's answer is told by: the look before the press, or the first at a box that came in front since.
    from: Option<SelSpot>,
    /// Until when the answer may come, once the button is up.
    until: Option<Mono>,
}

impl Click {
    /// True once `spot` is the app's answer: another caret or selection in the same box.
    fn taken(&mut self, spot: &SelSpot) -> bool {
        let what = |s: &SelSpot| (s.caret, s.offset, s.selected);
        let from = self.from.filter(|f| f.box_id == spot.box_id);
        self.from = from.or(Some(*spot));
        from.is_some_and(|f| what(&f) != what(spot))
    }
}

impl Actor {
    /// Looks at the focused box and feeds what it shows, `click` when a press and release that began in another app
    /// just came; a failed look, as from a hung app, hides the strip.
    pub(super) fn look(&mut self, click: bool) {
        let Some(run) = self.ports.run.as_mut() else {
            return;
        };
        let input = match run.look() {
            Ok(spot) => {
                self.clicked.take_if(|c| c.taken(&spot));
                // Only a click at a bare caret asks the clipboard, and only for its formats.
                let clip = click && bare(&spot) && run.clip_holds();
                Input::Look { spot, click, clip }
            }
            Err(_) => Input::Lost,
        };
        self.step(input);
    }

    /// Looks as the watch told a change, which is still the last click's while the app has not answered it.
    pub(super) fn wake(&mut self) {
        let now = self.ports.clock.now();
        let until = self.clicked.and_then(|c| c.until);
        self.look(until.is_some_and(|end| now < end));
    }

    /// A press on our windows (true) or in another app, which hides the strip; any press ends the edit's swallow and
    /// what was still the last click's.
    pub(super) fn pressed(&mut self, ours: bool) {
        self.press = Some(ours);
        let from = self.strip.last();
        self.clicked = (!ours).then_some(Click { from, until: None });
        self.swallow = false;
        if !ours {
            self.step(Input::Press);
        }
    }

    /// A release on our windows (true) or in another app: it looks, unless the press began on our windows or Grab
    /// carries it, so a drag select that ends over the keyboard still looks.
    pub(super) fn released(&mut self, ours: bool) {
        let began_out = self.press.take().map_or(!ours, |p| !p);
        if self.carrying || !began_out {
            return;
        }
        let end = self.ports.clock.now().saturating_add(self.settings.click());
        if let Some(click) = self.clicked.as_mut() {
            click.until = Some(end);
        }
        self.look(true);
    }

    /// A piece the keyboard typed is a key; a break, such as our Esc, also hides a selection until the next look, as
    /// the app may tell nothing. The one break right after our own edit is neither, so the act stays put away.
    pub(super) fn typed(&mut self, broke: bool) {
        if std::mem::take(&mut self.swallow) && broke {
            return;
        }
        self.clicked = None;
        self.step(Input::Key);
        if broke {
            self.step(Input::Lost);
        }
    }
}

/// True for a bare caret in a box that takes a paste.
fn bare(spot: &SelSpot) -> bool {
    let told = spot.caret.is_some() || spot.offset.is_some();
    spot.kind == SelKind::Editable && !spot.selected && told
}
