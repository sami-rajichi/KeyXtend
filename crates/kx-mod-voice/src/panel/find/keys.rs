//! The keyboard's keys on the shown page's aimed find line (ADR-0072): letters, Space, Backspace, Delete and a chip's
//! word change its text at the caret, Left and Right move the caret, and Enter lets the line go as a second click does.

use kx_module_api::Zeroizing;
use kx_module_api::caret::Side;
use kx_module_api::ports::{CloudLine, PanelKey};
use kx_module_api::text::SPACE;

use super::{Facts, Find, Panel, line_max};
use crate::line::Line;

impl Find {
    /// Delete at the caret; true when a letter went.
    fn delete(&mut self) -> bool {
        self.line.as_mut().is_some_and(Line::delete)
    }

    /// Moves the caret as the arrow on `side` does, in the text's reading direction.
    fn arrow(&mut self, side: Side) {
        if let Some(line) = &mut self.line {
            line.arrow(side);
        }
    }

    /// A chip's word on a line of `max` bytes, as one change: up to `erase` letters before the caret go, stopping at the
    /// line's start, then `text` goes in. True when the text changed: writing back what it erased is no change.
    fn word(&mut self, erase: u16, text: &str, max: usize) -> bool {
        let was = Zeroizing::new(self.text().to_owned());
        for _ in 0..erase {
            if !self.erase() {
                break;
            }
        }
        self.write(text, max);
        *was != self.text()
    }
}

impl Panel {
    /// True while the shown page's find line takes the keyboard's letters.
    pub(in crate::panel) fn find_aimed(&self) -> bool {
        self.shown_find().is_some_and(Find::aimed)
    }

    /// A key on the shown page's aimed find line; a text change goes back to page one. Esc goes to the app, and Up and
    /// Down do nothing.
    pub(in crate::panel) fn find_key(&mut self, key: &PanelKey, facts: &Facts<'_>) {
        let max = line_max(CloudLine::Find, facts.settings);
        let Some(find) = self.find_mut() else {
            return;
        };
        let changed = match key {
            PanelKey::Text(text) => find.write(text.expose(), max),
            PanelKey::Tick => find.write(&SPACE.to_string(), max),
            PanelKey::Erase => find.erase(),
            PanelKey::Delete => find.delete(),
            PanelKey::Word { erase, text } => find.word(*erase, text.expose(), max),
            PanelKey::Left => {
                find.arrow(Side::Left);
                false
            }
            PanelKey::Right => {
                find.arrow(Side::Right);
                false
            }
            PanelKey::Enter => {
                self.toggle_aim(facts);
                return;
            }
            PanelKey::Esc | PanelKey::Up | PanelKey::Down => false,
        };
        self.refind(changed);
    }
}
