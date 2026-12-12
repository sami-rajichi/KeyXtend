//! The find rows of the Models page and Compare, each its own (P13.5 design §5, ADR-0072): the chosen chip and the
//! search line last while the panel is open; a click aims the keyboard's keys at the line (`keys`) and holds the list's
//! language until it lets go, and a way to a row empties it. A change of the chip, the text or the list's language
//! goes back to page one; the Models page's tick clears, and Compare keeps its ticks.

mod keys;

use kx_module_api::Redacted;
use kx_module_api::ports::{
    CompareSheet, LayoutChanged, ModelChip, PanelLine, VoicePage, VoiceSheet, VoiceTab,
};

use super::typing::line_max;
use super::{Choice, Do, Key, Page, Panel};
use crate::line::Line;
use crate::view::Facts;

/// A page's find row as chosen and typed; its line is typed text, so it never prints.
#[derive(Clone, Debug)]
pub(crate) struct Find {
    /// The chip chosen, kept by value, so a chip no longer shown falls back to All.
    chip: ModelChip,
    /// The search line, made at its first letter.
    line: Option<Line>,
    /// The layout in front when the line was aimed, whose language the list keeps until the line lets go; `None` while
    /// the line does not take the keyboard's letters.
    held: Option<LayoutChanged>,
    /// The chips the last view drew, which a chip click names by place.
    drawn: Vec<ModelChip>,
    /// A chip was chosen since the panel opened; until then, Models opens on the language's choice.
    chosen: bool,
}

impl Default for Find {
    /// All, not chosen yet, with an empty line that is not aimed at.
    fn default() -> Self {
        Self {
            chip: ModelChip::All,
            line: None,
            held: None,
            drawn: Vec::new(),
            chosen: false,
        }
    }
}

impl Find {
    /// True once a chip was chosen since the panel opened.
    pub(crate) fn chosen(&self) -> bool {
        self.chosen
    }

    /// Chooses `chip`, as the first opening of Models does.
    pub(crate) fn open_on(&mut self, chip: ModelChip) {
        (self.chip, self.chosen) = (chip, true);
    }

    /// The chosen chip's place among `chips`; All's when it is not among them, as for a service turned Off.
    pub(crate) fn place(&self, chips: &[ModelChip]) -> usize {
        let at = |chip: &ModelChip| chips.iter().position(|c| c == chip);
        at(&self.chip)
            .or_else(|| at(&ModelChip::All))
            .unwrap_or_default()
    }

    /// True while This PC is chosen; its chip always shows.
    pub(crate) fn local(&self) -> bool {
        self.chip == ModelChip::Local
    }

    /// Notes the chips a view drew.
    pub(crate) fn drew(&mut self, chips: &[ModelChip]) {
        self.drawn.clear();
        self.drawn.extend_from_slice(chips);
    }

    /// Chooses `chip`; false when it is the one chosen, as before a first view, or the one the last view drew chosen.
    pub(crate) fn choose(&mut self, chip: &ModelChip) -> bool {
        let shown = self.drawn.get(self.place(&self.drawn));
        let same = self.chip == *chip || shown == Some(chip);
        self.open_on(chip.clone());
        !same
    }

    /// Goes back to All once the chosen chip is no longer among `chips`.
    pub(crate) fn follow(&mut self, chips: &[ModelChip]) {
        if !chips.contains(&self.chip) {
            self.chip = ModelChip::All;
        }
    }

    /// Aims the keyboard's letters at the line, its caret after the last letter, and holds `front` for the list.
    pub(crate) fn aim(&mut self, front: &LayoutChanged) {
        if let Some(line) = &mut self.line {
            line.end();
        }
        self.held = Some(front.clone());
    }

    /// Lets the line go, so the list follows the layout in front again; gives the layout it held.
    pub(crate) fn release(&mut self) -> Option<LayoutChanged> {
        self.held.take()
    }

    /// True while the line takes the keyboard's letters.
    pub(crate) fn aimed(&self) -> bool {
        self.held.is_some()
    }

    /// Types `text` at the caret, on a line taking letters up to `max` bytes; true when one went in.
    pub(crate) fn write(&mut self, text: &str, max: usize) -> bool {
        let line = self.line.get_or_insert_with(|| Line::new(max, false));
        line.write(text)
    }

    /// Backspace at the caret; true when a letter went.
    fn erase(&mut self) -> bool {
        self.line.as_mut().is_some_and(Line::erase)
    }

    /// Empties the line and lets it go; true when it held a letter or a layout.
    fn let_go(&mut self) -> bool {
        let held = self.release().is_some();
        self.clear() || held
    }

    /// Empties the line; true when it held a letter.
    fn clear(&mut self) -> bool {
        self.line.take().is_some_and(|line| !line.is_empty())
    }

    /// The text typed.
    pub(crate) fn text(&self) -> &str {
        self.line.as_ref().map_or("", Line::text)
    }

    /// The text before the caret.
    pub(crate) fn before(&self) -> &str {
        self.line.as_ref().map_or("", Line::before)
    }

    /// The caret, in the UTF-16 units the line draws before it.
    pub(crate) fn caret(&self) -> u32 {
        self.line.as_ref().map_or(0, Line::caret)
    }
}

impl Panel {
    /// A chip of the shown page's find row, by its place among the chips its last view drew, as a row click names a
    /// shown row.
    pub(super) fn chip(&mut self, at: u8) -> Vec<Do> {
        let chip = self
            .find_mut()
            .and_then(|f| f.drawn.get(usize::from(at)).cloned());
        chip.map_or_else(Vec::new, |c| self.choose_chip(&c))
    }

    /// Chooses `chip` on the shown page's find row; leaving This PC on Models drops the first download's folder
    /// question, a line only This PC shows.
    pub(super) fn choose_chip(&mut self, chip: &ModelChip) -> Vec<Do> {
        let changed = self.find_mut().is_some_and(|f| f.choose(chip));
        self.refind(changed);
        let models = self.page == Some(Page::Tab(VoiceTab::Models));
        if changed && models && !self.find.local() {
            self.offer = None;
        }
        Vec::new()
    }

    /// Shows the row a navigation aims at: This PC at row `id`'s page, with the search emptied and let go.
    pub(super) fn go_local(&mut self, id: Option<&str>) {
        self.local_row(id, Find::let_go);
    }

    /// Shows row `id` of a first download asked on the page once its folder is made: This PC at its page, the
    /// search emptied, the aim and the held language kept, as the row came from the held list.
    pub(super) fn show_local(&mut self, id: Option<&str>) {
        self.local_row(id, Find::clear);
    }

    /// This PC at row `id`'s page, the search emptied by `empty`; on the Models page alone, so Compare keeps its row.
    fn local_row(&mut self, id: Option<&str>, empty: fn(&mut Find) -> bool) {
        if self.page != Some(Page::Tab(VoiceTab::Models)) {
            return;
        }
        self.choose_chip(&ModelChip::Local);
        let changed = empty(&mut self.find);
        self.refind(changed);
        if let Some(id) = id {
            self.hold = Some(Key::Model(Choice::Row(id.to_owned())));
        }
    }

    /// A click on the shown page's find line: the first aims the keyboard's letters at it and holds the list's
    /// language, the next lets it go, and a list whose language changed goes back to page one. Compare's is ignored
    /// while its run is open or its Summary shows, as its line is not drawn, and takes a run's language its list kept.
    pub(super) fn toggle_aim(&mut self, facts: &Facts<'_>) {
        let compare = self.page == Some(Page::Tab(VoiceTab::Compare));
        if compare && (self.run_open() || self.summary.is_some()) {
            return;
        }
        let front = if compare {
            self.picks.aiming(facts.front)
        } else {
            facts.front.clone()
        };
        let Some(find) = self.find_mut() else {
            return;
        };
        let moved = if let Some(held) = find.release() {
            held.iso != facts.iso()
        } else {
            find.aim(&front);
            false
        };
        self.refind(moved);
    }

    /// The layout whose language the shown page's list keeps while its find line is aimed; `None` while the list
    /// follows the layout in front.
    pub(crate) fn held_front(&self) -> Option<LayoutChanged> {
        self.shown_find()?.held.clone()
    }

    /// The shown page's search line while aimed, which the keyboard aims its letters at: the text before its caret.
    pub(super) fn find_line(&self) -> Option<PanelLine> {
        let find = self.shown_find().filter(|f| f.aimed())?;
        Some(PanelLine::Search(Redacted::new(find.before().to_owned())))
    }

    /// Types `text` on the shown page's search line, at its caret, as far as `find_max` lets it, aimed or not.
    #[cfg(test)]
    pub(crate) fn find_write(&mut self, text: &str, facts: &Facts<'_>) {
        let max = line_max(kx_module_api::ports::CloudLine::Find, facts.settings);
        let changed = self.find_mut().is_some_and(|f| f.write(text, max));
        self.refind(changed);
    }

    /// Backspace on the shown page's search line.
    #[cfg(test)]
    pub(crate) fn find_erase(&mut self) {
        let changed = self.find_mut().is_some_and(Find::erase);
        self.refind(changed);
    }

    /// Empties the shown page's search line.
    #[cfg(test)]
    pub(crate) fn find_clear(&mut self) {
        let changed = self.find_mut().is_some_and(Find::clear);
        self.refind(changed);
    }

    /// The shown page's find row: the Models page's or Compare's; `None` on a page without one or on the Summary.
    fn shown_find(&self) -> Option<&Find> {
        on_page(self.finding(), (&self.find, &self.picks.find))
    }

    /// The shown page's find row, to change.
    fn find_mut(&mut self) -> Option<&mut Find> {
        on_page(self.finding(), (&mut self.find, &mut self.picks.find))
    }

    /// The page whose find row shows: none while Compare's Summary hides it.
    fn finding(&self) -> Option<Page> {
        self.page.filter(|_| self.summary.is_none())
    }

    /// After a `changed` find row, the list goes back to its first page with nothing held; the Models page's tick
    /// clears, while Compare keeps its ticks, hidden or not.
    fn refind(&mut self, changed: bool) {
        if changed {
            (self.at, self.hold) = (0, None);
            if self.page != Some(Page::Tab(VoiceTab::Compare)) {
                self.ticks.clear();
            }
        }
    }
}

/// Of the find rows `(models, compare)`, the one `page` shows; `None` for a page without one.
fn on_page<T>(page: Option<Page>, (models, compare): (T, T)) -> Option<T> {
    match page? {
        Page::Tab(VoiceTab::Models) => Some(models),
        Page::Tab(VoiceTab::Compare) => Some(compare),
        _ => None,
    }
}

/// The find row's chips `page` drew, on the Models page or Compare; none on another page.
pub(super) fn drawn(page: &VoicePage) -> Vec<ModelChip> {
    let find = match page.panel.as_ref().map(|p| &p.sheet) {
        Some(VoiceSheet::Models(sheet)) => Some(&sheet.find),
        Some(VoiceSheet::Compare(CompareSheet::Ready { find, .. })) => find.as_ref(),
        _ => None,
    };
    find.map(|f| f.chips.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
