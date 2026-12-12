//! Compare's Summary page (Compare texts design, decision 3): each model the list's language's order offers, then each
//! file of the user's own still in the folder, with its results over the set texts it read added up, best first, a
//! page at a time; a model the order no longer offers, or a file gone from the folder, drops out.

use kx_module_api::Redacted;
use kx_module_api::ports::{CompareSheet, Fingerprint, Pages, SummaryRow, VoiceSheet};

use super::Facts;
use crate::counts::Sum;
use crate::folder::Print;
use crate::models::table;
use crate::panel::{Key, Panel};

impl Panel {
    /// The Summary's shown page in `facts`' language, each model named by its row, or by its file after them.
    pub(super) fn summary_sheet(&mut self, facts: &Facts<'_>) -> (VoiceSheet, Pages) {
        let of = self.text_count(facts);
        let order = table()
            .map(|t| t.order(facts.iso()).rows)
            .unwrap_or_default();
        let offered = order.iter().map(|r| (r.print, r.name.clone()));
        let own = self.folder.others().filter_map(|f| match f.print {
            Print::Known(print) => Some((print, f.name.clone())),
            Print::Pending | Print::Failed => None,
        });
        let names: Vec<(Fingerprint, String)> = offered.chain(own).collect();
        let place = |m: &Fingerprint| names.iter().position(|(print, _)| print == m);
        let row = |sum: Sum| {
            let (_, name) = names.get(place(&sum.model)?)?;
            let row = SummaryRow {
                name: Redacted::new(name.clone()),
                wrong: sum.wrong,
                words: sum.words,
                wait_ms: sum.wait_ms,
                mb: sum.mb,
                read: sum.read,
                of,
            };
            Some((Key::Plain, row))
        };
        let list = facts.scores.sums(facts.iso(), of, place);
        let rows = list.into_iter().filter_map(row).collect();
        let (rows, pages) = self.paged(rows);
        (VoiceSheet::Compare(CompareSheet::Summary { rows }), pages)
    }
}
