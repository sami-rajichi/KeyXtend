//! A look's fonts on one system (ADR-0065's per-host pattern): Native draws each system's own UI font.

use kx_module_api::HostOs;
use serde::{Deserialize, Serialize};

use crate::look::{Look, check_metrics};

/// One system's fonts, named as `Look` names its own; the look's own fonts are Windows'.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HostFonts {
    /// Latin fonts, first found wins.
    pub latin_fonts: Vec<String>,
    /// Arabic fonts, first found wins.
    pub arabic_fonts: Vec<String>,
    /// Fonts for marks on a dotted circle; the look's own marks if it names them, else these Arabic fonts.
    #[serde(default)]
    pub mark_fonts: Vec<String>,
    /// The first Latin font's ascent, descent and cap height as shares of its size.
    pub font_metrics: [f32; 3],
    /// The legend size on modifiers, where this system's font sets wider than the look's own; else the look's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_legend_px: Option<f32>,
}

impl Look {
    /// This look as `host` draws it: its fonts become that system's, and no other system's are kept.
    pub fn on(&mut self, host: HostOs) {
        if let Some(f) = self.hosts.remove(host.name()) {
            self.latin_fonts = f.latin_fonts;
            self.arabic_fonts = f.arabic_fonts;
            self.mark_fonts = f.mark_fonts;
            self.font_metrics = f.font_metrics;
            self.mod_legend_px = f.mod_legend_px.unwrap_or(self.mod_legend_px);
        }
        self.hosts.clear();
    }

    /// Gives marks their fonts: the look's own if it names them, else each system's Arabic fonts.
    pub(crate) fn fill_marks(&mut self) {
        let named = self.mark_fonts.clone();
        for f in self.hosts.values_mut().filter(|f| f.mark_fonts.is_empty()) {
            f.mark_fonts.clone_from(if named.is_empty() {
                &f.arabic_fonts
            } else {
                &named
            });
        }
        if named.is_empty() {
            self.mark_fonts.clone_from(&self.arabic_fonts);
        }
    }

    /// Refuses a system that `HostOs` does not name, a system's odd font metrics, or a legend size that is not above 0.
    pub(crate) fn check_hosts(&self) -> Result<(), String> {
        for (name, f) in &self.hosts {
            if !HostOs::ALL.iter().any(|h| h.name() == name) {
                let known = HostOs::ALL.map(HostOs::name);
                return Err(format!("hosts.{name} is none of the systems {known:?}"));
            }
            check_metrics(f.font_metrics).map_err(|e| format!("hosts.{name}: {e}"))?;
            if let Some(px) = f.mod_legend_px.filter(|px| !px.is_finite() || *px <= 0.0) {
                return Err(format!("hosts.{name}: mod_legend_px {px} must be above 0"));
            }
        }
        Ok(())
    }
}
