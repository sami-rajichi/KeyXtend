//! The cloud panels with their longest content, which the fit test measures: each Cloud page of the services table's
//! rows, page by page, then with each row Off and the ticked one's Remove key, the Models page with every chip, its
//! widest memory line, and each part of each table service's card with every line on.

use super::cloud::{TRAINS, card, named};
use super::find::{every, row};
use super::sheets::{THIS_PC, folder};
use super::{Shown, paged, shown};
use kx_mod_voice::VoiceSettings;
use kx_mod_voice::cloud::Cloud;
use kx_mod_voice::models::{self, Row};
use kx_mod_voice::services::{Address, Service, Services, table};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    CardPart, CloudButton, CloudRow, CloudSheet, Fact, JobLimits, Memory, ModelRow, ModelState,
    ModelsSheet, PanelButton, ServiceMark, ServiceName, ServiceRow, Unavailable, VoiceSheet,
};
use kx_ui::UiSettings;
use std::cmp::Reverse;

/// The start of each long Cloud page's name, then its page number from 1, and of the same with each row Off.
const CLOUD_LONG: &str = "cloudLong-";
const CLOUD_LONG_OFF: &str = "cloudLongOff-";
/// The start of a service's long card's name, then its id: its first part, and its second.
const CARD_LONG: &str = "cardLong-";
const PRICE_LONG: &str = "cardLongPrice-";

/// The voice module's services table, which the long panels show whole.
pub(super) fn services() -> &'static Services {
    table().expect("the services table reads")
}

/// The warning a row of the table shows: its card's own, as the module draws it, Custom's too; else a named row's
/// training warning, as its long card does.
fn warn_id(s: &Service) -> Option<String> {
    let own = s.facts.warn.as_ref().map(|f| f.id.clone());
    own.or_else(|| s.name.is_some().then(|| TRAINS.to_owned()))
}

/// The rows a panel's page holds.
pub(super) fn per() -> usize {
    UiSettings::from_defaults()
        .expect("the [ui] defaults")
        .page_rows
}

/// Row `s` of the table on the Cloud page, untested, a named one with its warning mark, with the mark its address asks
/// for, or Off when `off`; `tick`ed or not.
fn long_row(s: &Service, tick: bool, off: bool) -> ServiceRow {
    let mark = match (off, &s.address) {
        (true, _) => ServiceMark::Off,
        (false, Address::Typed { .. }) => ServiceMark::NeedsAddress,
        (false, _) => ServiceMark::NeedsKey,
    };
    ServiceRow {
        name: s.shown(),
        mark,
        untested: true,
        free: s.name.is_some().then(|| s.facts.free.clone()),
        warn: warn_id(s),
        tick,
    }
}

/// The Cloud pages with every row of the table, a panel's rows to a page, each page's first row ticked; all `off`, the
/// ticked one with its key sealed, as Remove key then shows in the footer.
fn cloud_long(off: bool) -> Vec<Shown> {
    let rows = services().rows();
    let count = u16::try_from(rows.len().div_ceil(per())).expect("a few pages");
    let acts = if off {
        vec![CloudButton::Facts, CloudButton::Remove, CloudButton::On]
    } else {
        vec![CloudButton::Facts, CloudButton::Lines, CloudButton::Off]
    };
    let page = |(at, part): (u16, &[Service])| {
        let rows = part.iter().zip(0..).map(|(s, i)| long_row(s, i == 0, off));
        let sheet = VoiceSheet::Cloud(CloudSheet {
            on: true,
            rows: rows.collect(),
            acts: acts.clone(),
        });
        paged(shown(sheet, &[]), at, count, 1)
    };
    (0..count).zip(rows.chunks(per())).map(page).collect()
}

/// A cloud model `name` of `service` at `mark`, maybe one that keeps nothing it cannot promise.
fn model(name: &str, service: ServiceName, mark: ServiceMark, na: bool) -> ModelRow {
    ModelRow {
        name: Redacted::new(name.to_owned()),
        bytes: 0,
        default: false,
        state: ModelState::Ready,
        used: false,
        tick: false,
        fetch: None,
        cloud: Some(CloudRow {
            service,
            mark,
            unavailable: na.then_some(Unavailable::KeepNothing),
        }),
    }
}

/// The Models page under All with every service's chip, Groq's models, a typed Custom model and one no keep-nothing
/// host serves.
fn models_long() -> VoiceSheet {
    let mut used = model(
        "Whisper Large v3 Turbo",
        named("Groq"),
        ServiceMark::Ready,
        false,
    );
    (used.used, used.tick) = (true, true);
    let rows = vec![
        used,
        model("Whisper Large v3", named("Groq"), ServiceMark::Ready, false),
        model(
            "whisper-large-v3-turbo",
            ServiceName::Custom,
            ServiceMark::NeedsAddress,
            false,
        ),
        model(
            "voxtral-small",
            named("OpenRouter"),
            ServiceMark::Ready,
            true,
        ),
    ];
    VoiceSheet::Models(ModelsSheet {
        rows,
        best: None,
        untested: false,
        slow: false,
        folder: None,
        offer: None,
        band: None,
        find: row(0, &every()),
    })
}

/// The Models page under This PC with the table's heaviest models first, on a PC just short of the first at the most
/// work memory: that one the default and Not for this PC, its line the widest memory numbers beside both marks.
fn models_unfit() -> Shown {
    let table = models::table().expect("the models table");
    let mut heavy: Vec<&Row> = table.rows().iter().collect();
    heavy.sort_by_key(|r| Reverse(r.cpu_mb));
    let job = *JobLimits::JOB_MB.end();
    let need = heavy[0].cpu_mb + job;
    let pc = Memory {
        total_mb: need - 1,
        free_mb: need - 2,
    };
    let rows = heavy.iter().take(per()).zip(0..).map(|(r, i)| ModelRow {
        name: Redacted::new(r.name.clone()),
        bytes: r.bytes,
        default: i == 0,
        state: r.not_here(&pc, job).unwrap_or(ModelState::Missing),
        used: false,
        tick: false,
        fetch: None,
        cloud: None,
    });
    let sheet = VoiceSheet::Models(ModelsSheet {
        rows: rows.collect(),
        best: Some(heavy[0].name.clone()),
        untested: false,
        slow: true,
        folder: Some(folder()),
        offer: None,
        band: None,
        find: row(THIS_PC, &[]),
    });
    let count = u16::try_from(heavy.len().div_ceil(per())).expect("a few pages");
    let acts = [PanelButton::Change, PanelButton::Open];
    paged(shown(sheet, &acts), 0, count, 0)
}

/// Part `part` of service `s`'s card as the module builds it from the table, asking again, old and untested, with the
/// training warning when the table gives it none.
fn card_long(s: &Service, part: CardPart) -> VoiceSheet {
    let settings = VoiceSettings::from_defaults().expect("the [voice] defaults");
    let mut c = Cloud::new(services(), false).card(&settings, s, s.facts.read);
    let VoiceSheet::Card(sample) = card(true) else {
        unreachable!("a card")
    };
    c.warn = c.warn.or_else(|| sample.warn.clone());
    (c.old, c.untested, c.on, c.part) = (true, true, None, part);
    VoiceSheet::Card(Box::new(c))
}

/// The longest cloud panels, by name; a card shows its first part on page 1 of 2, and its second on page 2. Each
/// Cloud page is named by its number, and each service of the table has its card's two parts.
pub fn panels() -> Vec<(String, Shown)> {
    let two = |sheet, at| paged(shown(sheet, &[]), at, 2, 0);
    let models = paged(shown(models_long(), &[PanelButton::Use]), 0, 1, 1);
    let mut out = vec![("modelsLong".to_owned(), models)];
    for (start, off) in [(CLOUD_LONG, false), (CLOUD_LONG_OFF, true)] {
        let pages = cloud_long(off).into_iter().enumerate();
        out.extend(pages.map(|(i, s)| (format!("{start}{}", i + 1), s)));
    }
    for s in services().rows() {
        out.push((
            format!("{CARD_LONG}{}", s.id),
            two(card_long(s, CardPart::Voice), 0),
        ));
        out.push((
            format!("{PRICE_LONG}{}", s.id),
            two(card_long(s, CardPart::Price), 1),
        ));
    }
    out.push(("modelsUnfit".to_owned(), models_unfit()));
    out
}

/// Every row of the table shows on the long Cloud pages, a panel's rows to a page, so the fit test measures each one.
#[test]
fn the_long_cloud_pages_hold_every_row_of_the_table_page_by_page() {
    let per = per();
    let all: Vec<ServiceName> = services().rows().iter().map(Service::shown).collect();
    let named = panels()
        .into_iter()
        .filter(|(n, _)| n.starts_with(CLOUD_LONG));
    let pages: Vec<Shown> = named.map(|(_, s)| s).collect();
    let count = u16::try_from(all.len().div_ceil(per)).expect("a few pages");
    assert_eq!(pages.len(), usize::from(count), "one panel a page");
    let mut shown = Vec::new();
    for (at, p) in (0..count).zip(&pages) {
        assert_eq!(p.pages, (at, count), "page {at}");
        let VoiceSheet::Cloud(c) = &p.sheet else {
            panic!("a Cloud page")
        };
        assert!(c.rows.len() <= per, "page {at} keeps a page of rows");
        shown.extend(c.rows.iter().map(|r| r.name.clone()));
    }
    assert_eq!(shown, all);
}

/// A Custom row shows its own warning as the module does, and none without one, so the fit test measures it too.
#[test]
fn a_custom_row_shows_its_own_warning_and_none_without_one() {
    let rows = services().rows();
    let mut custom = rows
        .iter()
        .find(|s| s.name.is_none())
        .expect("Custom")
        .clone();
    let own = long_row(&custom, false, false).warn;
    assert_eq!(own, None, "no warning of its own");
    custom.facts.warn = Some(Fact {
        id: "keeps-logs".to_owned(),
        args: Vec::new(),
        warn: true,
    });
    let warn = long_row(&custom, false, false).warn;
    assert_eq!(warn.as_deref(), Some("keeps-logs"));
}

/// The unfit page's default needs the most memory a model may ask for, and the PC lacks it, so its line is the widest.
#[test]
fn the_unfit_pages_default_needs_the_most_memory_a_model_may_ask_for() {
    let VoiceSheet::Models(m) = models_unfit().sheet else {
        panic!("the Models page")
    };
    let rows = models::table().expect("the models table").rows();
    let most = rows.iter().map(|r| r.cpu_mb).max().expect("a model") + JobLimits::JOB_MB.end();
    assert!(m.rows[0].default, "the heaviest is the default");
    let ModelState::NotHere { need_mb, .. } = m.rows[0].state else {
        panic!("Not for this PC")
    };
    assert_eq!(need_mb, most, "at the most memory");
}
