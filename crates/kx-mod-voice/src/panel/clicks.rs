//! A click on the panel and its header and footer buttons: each goes to the page or part it names, for the language
//! the list is in; a click by place on rows or find chips that changed since is dropped.

use kx_module_api::ports::{BarButton, PanelButton, VoiceAct, VoiceClick, VoiceTab};

use super::{Do, Page, Panel, wrap};
use crate::view::Facts;

impl Panel {
    /// A click on the panel, or the bar's Stop or Cancel that the flow gave Compare (`Out::Lent`). A click by place on
    /// rows or find chips that changed since is dropped.
    pub fn click(&mut self, act: &VoiceAct, facts: &Facts<'_>) -> Vec<Do> {
        let row = |r: &u8| usize::from(*r);
        if self.stale(act) {
            return Vec::new();
        }
        match &act.click {
            VoiceClick::Rows(rows) => self.rows = row(rows),
            VoiceClick::Texts(sets) => self.sets.clone_from(sets),
            VoiceClick::Text(at) => self.tap_text(*at, facts),
            VoiceClick::Open(VoiceTab::Cloud)
            | VoiceClick::Cloud(_)
            | VoiceClick::Service(_)
            | VoiceClick::SetKey(_)
            | VoiceClick::SetAddress(_)
            | VoiceClick::SetModel(_)
            | VoiceClick::Save(_)
            | VoiceClick::Paste(_)
            | VoiceClick::Caret { .. }
            | VoiceClick::KeepNothing(_) => return self.cloud_click(&act.click, facts),
            VoiceClick::Chip(at) => return self.chip(*at),
            VoiceClick::Open(tab) if self.page == Some(Page::Home) => {
                return self.open_tab(*tab, facts);
            }
            VoiceClick::Page { back } => self.turn(*back),
            VoiceClick::Row(at) => return self.row(row(at)),
            VoiceClick::Fetch { row: at, button } => return self.fetch_button(row(at), *button),
            VoiceClick::Flip(at) => return self.flip(row(at), facts.settings),
            VoiceClick::Step { row: at, up } => return self.step(row(at), *up, facts.settings),
            VoiceClick::Button(button) => return self.button(*button, facts),
            VoiceClick::Compare { set, at } => return self.start(set, *at, facts),
            VoiceClick::Confirm(yes) => return self.confirm(*yes, facts),
            VoiceClick::Bar(BarButton::Stop) => return wrap(self.compare.stop()),
            VoiceClick::Bar(BarButton::Cancel) => return wrap(self.compare.cancel()),
            // "Use the local model" is the flow's.
            VoiceClick::Open(_) | VoiceClick::Bar(_) | VoiceClick::Over(_) | VoiceClick::Local => {}
        }
        Vec::new()
    }

    /// A header or footer button, where the page offers it now, for the language its list is in.
    fn button(&mut self, button: PanelButton, facts: &Facts<'_>) -> Vec<Do> {
        let held = self.list_front();
        let facts = &facts.holding(held.as_ref());
        if !self.acts(facts).contains(&button) {
            return Vec::new();
        }
        self.note = None;
        if let (PanelButton::Use, Some((service, model))) = (button, self.cloud_ticked()) {
            return self.cloud_pick(&service, model.expose(), facts);
        }
        match (button, self.page) {
            (PanelButton::Back, _) => self.back(),
            (PanelButton::Close, _) => self.close(),
            (_, Some(Page::Tab(VoiceTab::Models) | Page::Folders)) => {
                self.models_button(button, facts)
            }
            (_, Some(Page::Tab(VoiceTab::Device))) => self.device_button(button, facts),
            (_, Some(Page::Tab(VoiceTab::Compare))) => self.compare_button(button, facts),
            (_, Some(Page::Tab(VoiceTab::History))) => self.history_button(button, facts),
            _ => Vec::new(),
        }
    }
}
