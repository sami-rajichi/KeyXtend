//! When the strip shows, moves and hides (P10 design "When the chips show" and "When the chips hide"): one state
//! machine over the looks and the user's acts, on `Mono` time only. Each new strip gets a new round, so a click on an
//! old strip does nothing.

mod input;

pub use input::{Board, Input, Pick, StripConfig};

use kx_module_api::Mono;
use kx_module_api::ports::{ChipsView, Legend, Rect, SelChip, SelKind, SelSpot, StripSpot};

use crate::chips::{At, chips};

/// A strip to show, before it has a round.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Draft {
    /// The keycaps, in `SelChip::ALL`'s order.
    chips: Vec<SelChip>,
    /// Where it goes.
    spot: StripSpot,
    /// The box it acts on.
    box_id: u64,
    /// That box's kind.
    kind: SelKind,
    /// What each keycap shows, so a new look setting draws a new strip.
    legend: Legend,
}

/// The strip shown.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Live {
    /// Its round.
    round: u32,
    /// What it shows.
    draft: Draft,
    /// The target it carries, kept for its whole life so a new choice never redraws it.
    to: Option<String>,
}

impl Live {
    /// The view of this strip, with `acted`'s tick if any.
    fn view(&self, acted: Option<SelChip>) -> ChipsView {
        ChipsView::Shown {
            round: self.round,
            chips: self.draft.chips.clone(),
            spot: self.draft.spot,
            acted,
            legend: self.draft.legend,
            to: self.to.clone(),
        }
    }

    /// True when the strip of `round` shows `chip`.
    fn shows(&self, round: u32, chip: SelChip) -> bool {
        self.round == round && self.draft.chips.contains(&chip)
    }
}

/// The caret's Paste while it lasts; its box shows in `Debug` only as redacted.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Caret {
    /// The editable box clicked into.
    box_id: u64,
    /// The caret's box, twice, and its screen.
    spot: StripSpot,
    /// When it ends.
    until: Mono,
}

impl Caret {
    /// True while `spot` shows the same bare caret in the same editable box.
    fn holds(&self, spot: &SelSpot) -> bool {
        let same = spot.box_id == self.box_id && spot.caret == Some(self.spot.first);
        same && spot.kind == SelKind::Editable && !spot.selected
    }
}

/// The strip's state: what the last look saw, the caret's Paste, what the user put away, and the strip shown.
#[derive(Clone, Debug, Default)]
pub struct Strip {
    /// The settings it follows.
    cfg: StripConfig,
    /// Where the keyboard is.
    board: Board,
    /// A panel line is aimed at.
    aimed: bool,
    /// The last look, until one fails.
    last: Option<SelSpot>,
    /// The caret's Paste while it lasts.
    caret: Option<Caret>,
    /// The box whose selection an act put away; it stays hidden, even when scrolled or moved, until a press, a key, a
    /// look with no selection or a look of another box.
    dismissed: Option<u64>,
    /// The strip shown.
    live: Option<Live>,
    /// The last round given.
    round: u32,
}

impl Strip {
    /// A hidden strip that follows `cfg`.
    #[must_use]
    pub fn new(cfg: StripConfig) -> Self {
        Self {
            cfg,
            ..Self::default()
        }
    }

    /// Takes `input` at `now`; the view to send when it changed.
    pub fn step(&mut self, input: Input, now: Mono) -> Option<ChipsView> {
        match input {
            Input::Look { spot, click, clip } => self.look(spot, click, clip, now),
            Input::Lost => (self.last, self.caret) = (None, None),
            Input::Key => self.key(),
            // A press starts a new choice: the next look decides, even for the same text.
            Input::Press => (self.last, self.caret, self.dismissed) = (None, None, None),
            Input::Aimed(on) => self.aimed = on,
            Input::Board(board) => self.board = board,
            Input::Acted { round, chip } => return self.acted(round, chip),
            Input::Tick => {}
        }
        self.settle(now)
    }

    /// The click of `chip` on the strip of `round`, when that strip is live and shows it.
    #[must_use]
    pub fn pick(&self, round: u32, chip: SelChip) -> Option<Pick> {
        let live = self.live.as_ref().filter(|l| l.shows(round, chip))?;
        Some(Pick {
            chip,
            box_id: live.draft.box_id,
            kind: live.draft.kind,
        })
    }

    /// When the caret's Paste ends, for the caller's wait.
    #[must_use]
    pub fn ends(&self) -> Option<Mono> {
        self.caret.map(|c| c.until)
    }

    /// Translate opens in `code` from now on; the next strip carries it.
    pub fn retarget(&mut self, code: &str) {
        self.cfg.to = Some(code.to_owned());
    }

    /// The strip shown now.
    #[must_use]
    pub fn view(&self) -> ChipsView {
        self.live
            .as_ref()
            .map_or(ChipsView::Hidden, |l| l.view(None))
    }

    /// Ends the caret's Paste, and what was put away with the look that saw it, so the next look decides.
    fn key(&mut self) {
        if self.dismissed.take().is_some() {
            self.last = None;
        }
        self.caret = None;
    }

    /// The box of the last look's selection, for an act to put away.
    fn put_away(&self) -> Option<u64> {
        self.last.filter(|s| s.selected).map(|s| s.box_id)
    }

    /// Notes a look: one with no selection or of another box ends what was put away, a moved caret ends its Paste,
    /// and a click into an editable box with something to paste starts one.
    fn look(&mut self, spot: SelSpot, click: bool, clip: bool, now: Mono) {
        if self
            .dismissed
            .is_some_and(|id| id != spot.box_id || !spot.selected)
        {
            self.dismissed = None;
        }
        if self.caret.is_some_and(|c| !c.holds(&spot)) {
            self.caret = None;
        }
        let pastes = !chips(&self.cfg.rules, spot.kind, At::Caret { clip }).is_empty();
        if click && pastes && !spot.selected {
            let until = now.saturating_add(self.cfg.caret);
            self.caret = spot.caret.map(|at| Caret {
                box_id: spot.box_id,
                spot: StripSpot {
                    first: at,
                    last: at,
                    screen: spot.screen,
                    board: false,
                },
                until,
            });
        }
        self.last = Some(spot);
    }

    /// Shows the tick of `chip` on the live strip of `round` and ends that strip, sending no `Hidden`, as the ui fades
    /// a ticked strip itself; the selection is put away, so the app's own event for the act never brings it straight
    /// back.
    fn acted(&mut self, round: u32, chip: SelChip) -> Option<ChipsView> {
        let live = self.live.take_if(|l| l.shows(round, chip))?;
        (self.dismissed, self.caret) = (self.put_away(), None);
        Some(live.view(Some(chip)))
    }

    /// Ends a caret's Paste that is over or blocked, then shows what is due, if it changed.
    fn settle(&mut self, now: Mono) -> Option<ChipsView> {
        if self.blocked() || self.caret.is_some_and(|c| now >= c.until) {
            self.caret = None;
        }
        let target = if self.blocked() { None } else { self.due() };
        if self.live.as_ref().map(|l| &l.draft) == target.as_ref() {
            return None;
        }
        let Some(draft) = target else {
            self.live = None;
            return Some(ChipsView::Hidden);
        };
        self.round = self.round.saturating_add(1);
        let live = Live {
            round: self.round,
            draft,
            to: self.cfg.to.clone(),
        };
        let view = live.view(None);
        self.live = Some(live);
        Some(view)
    }

    /// Nothing shows: the helper is off, a panel line is aimed at, or the keyboard is away.
    fn blocked(&self) -> bool {
        let away = match self.board {
            Board::Open => false,
            Board::Minimised => !self.cfg.minimised,
            Board::Tray => true,
        };
        !self.cfg.rules.on || self.aimed || away
    }

    /// The strip due: the last look's selection unless put away, else the caret's Paste.
    fn due(&self) -> Option<Draft> {
        let (rules, legend) = (&self.cfg.rules, self.cfg.look);
        let shown = self.last.filter(|s| self.dismissed != Some(s.box_id));
        let selection = shown.and_then(|spot| {
            let chips = chips(rules, spot.kind, At::Selection);
            let draft = Draft {
                chips,
                spot: lines(spot)?,
                box_id: spot.box_id,
                kind: spot.kind,
                legend,
            };
            (!draft.chips.is_empty()).then_some(draft)
        });
        selection.or_else(|| {
            let caret = self.caret?;
            let at = chips(rules, SelKind::Editable, At::Caret { clip: true });
            (!at.is_empty()).then_some(Draft {
                chips: at,
                spot: caret.spot,
                box_id: caret.box_id,
                kind: SelKind::Editable,
                legend,
            })
        })
    }
}

/// Where the strip of `spot`'s selection goes; `None` with no text, or no line box from an app that did not hide its
/// place. One box told serves as both; an app that hides its place gets the strip by the keyboard.
fn lines(spot: SelSpot) -> Option<StripSpot> {
    if spot.selected && spot.unplaced {
        return Some(StripSpot {
            first: Rect::default(),
            last: Rect::default(),
            screen: spot.screen,
            board: true,
        });
    }
    let first = spot.first.or(spot.last)?;
    let last = spot.last.or(spot.first)?;
    let line = StripSpot {
        first,
        last,
        screen: spot.screen,
        board: false,
    };
    spot.selected.then_some(line)
}

#[cfg(test)]
mod props;
#[cfg(test)]
mod tests;
