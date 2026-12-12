//! The find row the Models page and Compare share (design §5): its chips, its search line as a typed line of the panel,
//! and Compare's one ticking list of local and cloud models, each printing no typed text, caret or model name.

use super::panel::{holds, service, shown};
use super::{hidden, keeps_secrets};
use crate::REDACTED_MARKER;
use crate::Redacted;
use crate::ports::voice::*;

/// A caret no output may show.
const AT: u32 = 4417;

/// A find row on This PC, aimed at, its text and caret hidden, matching nothing.
fn find() -> FindRow {
    FindRow {
        chips: vec![
            ModelChip::All,
            ModelChip::Local,
            ModelChip::Service(service()),
        ],
        chip: 1,
        text: hidden(0),
        caret: Redacted::new(AT),
        aimed: true,
        none: true,
    }
}

/// True when `shown` holds neither a secret nor the caret.
fn hides(shown: &str) -> bool {
    keeps_secrets(shown) && !shown.contains(&AT.to_string())
}

#[test]
fn every_chip_kind_is_listed_and_names_its_service() {
    let chips = [
        ModelChip::All,
        ModelChip::Local,
        ModelChip::Service(service()),
        ModelChip::Service(ServiceName::Custom),
    ];
    let kinds = chips.each_ref().map(|c| match c {
        ModelChip::All => "all",
        ModelChip::Local => "local",
        ModelChip::Service(_) => "service",
    });
    assert_eq!(kinds, ["all", "local", "service", "service"]);
    let shown = format!("{chips:?}");
    holds(
        &shown,
        &[
            "All",
            "Local",
            "Service(Named(\"Service A\"))",
            "Service(Custom)",
        ],
    );
}

#[test]
fn the_find_row_starts_with_all_alone_not_aimed_and_empty() {
    let row = FindRow::default();
    assert_eq!(row.chips, [ModelChip::All]);
    assert_eq!(row.chip, 0);
    assert!(row.text.expose().is_empty());
    assert_eq!(*row.caret.expose(), 0);
    assert!(!row.aimed && !row.none);
}

#[test]
fn a_find_row_never_prints_its_text_or_caret() {
    let shown = format!("{:?}", find());
    assert!(hides(&shown), "{shown}");
    holds(
        &shown,
        &["chip: 1", "aimed: true", "none: true", REDACTED_MARKER],
    );
}

#[test]
fn the_find_line_is_a_typed_line_whose_caret_and_paste_name_it() {
    assert!(CloudLine::ALL.contains(&CloudLine::Find));
    let clicks = [
        VoiceClick::Chip(2),
        VoiceClick::Caret {
            line: CloudLine::Find,
            at: Redacted::new(AT),
        },
        VoiceClick::Paste(CloudLine::Find),
    ];
    let shown = format!("{clicks:?}");
    assert!(hides(&shown), "{shown}");
    holds(&shown, &["Chip(2)", "line: Find", "Paste(Find)"]);
}

#[test]
fn the_models_page_carries_its_find_row_hidden() {
    let sheet = ModelsSheet {
        rows: Vec::new(),
        best: None,
        untested: false,
        slow: false,
        folder: None,
        offer: None,
        band: None,
        find: find(),
    };
    let shown = shown(VoiceSheet::Models(sheet));
    assert!(hides(&shown), "{shown}");
    holds(&shown, &["find: FindRow", "Local, Service("]);
}

#[test]
fn compare_ticks_local_and_cloud_models_in_one_list_without_printing_their_names() {
    let local = ComparePick {
        name: hidden(2),
        service: None,
        tick: true,
    };
    let cloud = ComparePick {
        name: hidden(1),
        service: Some(service()),
        tick: false,
    };
    let ready = CompareSheet::Ready {
        models: 1,
        device: DeviceLabel::Cpu,
        mic: CompareMic::Closed,
        picks: vec![local, cloud],
        find: Some(find()),
        send: Vec::new(),
        text: None,
        missing: false,
    };
    let shown = shown(VoiceSheet::Compare(ready));
    assert!(hides(&shown), "{shown}");
    let parts = [
        "service: None, tick: true",
        "service: Some(Named(\"Service A\")), tick: false",
        "find: Some(FindRow",
    ];
    holds(&shown, &parts);
}
