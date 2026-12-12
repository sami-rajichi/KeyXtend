//! The find row's pages the Qt Quick tests draw (P13.5 design §5): a search typed and aimed, one that matches nothing,
//! a chip with no model, an Arabic search, every service's chip, the cloud band after the rows or alone on a last page,
//! and Compare's local and cloud picks with their ticks, then while it records, with no find row.

use super::cloud::named;
use super::long::services;
use super::{Shown, counted, paged, shown};
use kx_mod_voice::services::Service;
use kx_module_api::Redacted;
use kx_module_api::ports::{
    CloudBand, CloudRow, CompareMic, ComparePick, CompareSheet, DeviceLabel, DeviceName, FindRow,
    ModelChip, ModelRow, ModelState, ModelsSheet, PanelButton, ServiceMark, ServiceName,
    VoiceSheet,
};

/// A search the panels type, one that matches nothing, and an Arabic one.
const TYPED: &str = "whisper";
const NONE: &str = "granite";
const ARABIC: &str = "نموذج";
/// The ticked picks a search that matches nothing hides on Compare.
const HIDDEN_TICKS: u16 = 2;

/// A find row on All, This PC and each of `services`, `chip` chosen, with nothing typed.
pub(super) fn row(chip: u8, services: &[ServiceName]) -> FindRow {
    let cloud = services.iter().cloned().map(ModelChip::Service);
    FindRow {
        chips: [ModelChip::All, ModelChip::Local]
            .into_iter()
            .chain(cloud)
            .collect(),
        chip,
        ..FindRow::default()
    }
}

/// `f` with `text` typed and aimed, the caret at its end; `none` when it matches nothing.
fn typed(f: FindRow, text: &str, none: bool) -> FindRow {
    let caret = u32::try_from(text.encode_utf16().count()).expect("a short search");
    FindRow {
        text: Redacted::new(text.to_owned()),
        caret: Redacted::new(caret),
        aimed: true,
        none,
        ..f
    }
}

/// Every offered service in the Cloud page's order, as the chips name them.
pub(super) fn every() -> Vec<ServiceName> {
    let rows = services().rows().iter().filter(|r| r.offered);
    rows.map(Service::shown).collect()
}

/// A model named `name`, ready on this PC or, with `service`, in the cloud.
fn model(name: &str, service: Option<&str>) -> ModelRow {
    ModelRow {
        name: Redacted::new(name.to_owned()),
        bytes: if service.is_some() { 0 } else { 620 << 20 },
        default: false,
        state: ModelState::Ready,
        used: false,
        tick: false,
        fetch: None,
        cloud: service.map(|s| CloudRow {
            service: named(s),
            mark: ServiceMark::Ready,
            unavailable: None,
        }),
    }
}

/// The Models page with `rows` under `find`, with no band and no local line.
fn models(rows: Vec<ModelRow>, find: FindRow) -> VoiceSheet {
    VoiceSheet::Models(ModelsSheet {
        rows,
        best: None,
        untested: false,
        slow: false,
        folder: None,
        offer: None,
        band: None,
        find,
    })
}

/// The Models page under All with `rows` and the cloud band `band` in the row after them, on page `at` of `count`.
fn banded(rows: Vec<ModelRow>, band: CloudBand, at: u16, count: u16) -> Shown {
    let VoiceSheet::Models(mut sheet) = models(rows, row(0, &[])) else {
        unreachable!("the Models page")
    };
    sheet.band = Some(band);
    paged(shown(VoiceSheet::Models(sheet), &[]), at, count, 0)
}

/// Compare's pick `name`, on this PC or of `service`, `tick`ed or not.
fn pick(name: &str, service: Option<&str>, tick: bool) -> ComparePick {
    ComparePick {
        name: Redacted::new(name.to_owned()),
        service: service.map(named),
        tick,
    }
}

/// Compare on `models` with `picks` under `find`, its warning naming the services of the ticked cloud picks; with no
/// find row it records, so its microphone reads.
fn compare(models: u16, picks: Vec<ComparePick>, find: Option<FindRow>) -> VoiceSheet {
    let ticked = picks.iter().filter(|p| p.tick);
    let send = ticked.filter_map(|p| p.service.clone()).collect();
    let mic = if find.is_some() {
        CompareMic::Closed
    } else {
        CompareMic::Reading
    };
    VoiceSheet::Compare(CompareSheet::Ready {
        models,
        device: DeviceLabel::Auto(DeviceName::Cpu),
        mic,
        picks,
        find,
        send,
        text: Some(0),
        missing: false,
    })
}

/// Compare's picks in its order: two on this PC, then one of Groq and one of `OpenRouter`, the first local and the
/// last cloud one `tick`ed.
fn picks(tick: bool) -> Vec<ComparePick> {
    vec![
        pick("Parakeet TDT 0.6b v3", None, tick),
        pick("Whisper Large v3 Turbo", None, false),
        pick("Whisper Large v3", Some("Groq"), false),
        pick("Voxtral Mini Transcribe 3", Some("OpenRouter"), tick),
    ]
}

/// The Models pages of the find row and of the cloud band in a row's place, by name.
fn models_panels() -> Vec<(&'static str, Shown)> {
    let clouds = [named("Groq"), named("OpenRouter")];
    let found = vec![
        model("Whisper Large v3 Turbo", None),
        model("Whisper Large v3 Turbo", Some("Groq")),
    ];
    let local = vec![
        model("Parakeet TDT 0.6b v3", None),
        model("Whisper Large v3 Turbo", None),
    ];
    let one = |sheet| paged(shown(sheet, &[PanelButton::Use]), 0, 1, 0);
    vec![
        (
            "findTyped",
            one(models(found, typed(row(0, &clouds), TYPED, false))),
        ),
        (
            "findNone",
            one(models(Vec::new(), typed(row(0, &clouds), NONE, true))),
        ),
        ("findHere", one(models(Vec::new(), row(2, &clouds)))),
        (
            "findArabic",
            one(models(Vec::new(), typed(row(0, &clouds), ARABIC, true))),
        ),
        (
            "findSix",
            one(models(
                vec![model("Whisper Large v3", Some("Groq"))],
                row(0, &every()),
            )),
        ),
        ("bandOff", banded(local, CloudBand::Off, 0, 1)),
        ("bandAlone", banded(Vec::new(), CloudBand::NoneOn, 1, 2)),
    ]
}

/// The find row's pages, by name: Models', then Compare's with two ticks, none, a search that matches nothing while
/// two picks stay ticked, and the two ticked ones its run records for, with no find row.
pub fn panels() -> Vec<(String, Shown)> {
    let chips = row(0, &[named("Groq"), named("OpenRouter")]);
    let all = u16::try_from(picks(true).len()).expect("a page of picks");
    let page = |picks, find| counted(shown(compare(all, picks, find), &[PanelButton::Summary]));
    let mut none = page(Vec::new(), Some(typed(chips.clone(), NONE, true)));
    none.ticked = HIDDEN_TICKS;
    let planned: Vec<_> = picks(true).into_iter().filter(|p| p.tick).collect();
    let run = u16::try_from(planned.len()).expect("a page of picks");
    let recording = counted(shown(compare(run, planned, None), &[PanelButton::Cancel]));
    let mut out = models_panels();
    out.extend([
        ("compareFind", page(picks(true), Some(chips.clone()))),
        ("compareZero", page(picks(false), Some(chips))),
        ("compareNone", none),
        ("compareRecording", recording),
    ]);
    out.into_iter()
        .map(|(name, s)| (name.to_owned(), s))
        .collect()
}
