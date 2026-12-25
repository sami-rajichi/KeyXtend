//! The made-up facts from which the Voice panel draws a picture's page, and the clicks that lead there.

use super::{
    CARD, CARD_MB, CORES, DRIVER, DRIVES, GAIN, MEMORY_MB, MINUTE_MS, NEUTRAL, Place, READS, Words,
};
use kx_mod_voice::cloud::Cloud;
use kx_mod_voice::counts::{Checked, Checks, Scores};
use kx_mod_voice::flow::Kept;
use kx_mod_voice::history::{History, Rules, Stamp};
use kx_mod_voice::models::Row;
use kx_mod_voice::panel::Panel;
use kx_mod_voice::view::Facts;
use kx_mod_voice::{ServiceOn, VoiceSettings, services};
use kx_module_api::ports::{
    BarPlace, CardId, Device, DeviceKind, Drive, FolderScan, LayoutChanged, LayoutId, LocalTime,
    MB, Memory, ModelFile, SetTexts, Verdict, VoiceAct, VoiceBar, VoiceClick, VoicePage,
    VoicePanel, VoiceSheet, VoiceTab,
};
use kx_module_api::{Redacted, Zeroizing};
use std::collections::BTreeSet;

/// The open panel with what the module would know: a made-up PC with one model in a made-up folder, no text kept, and
/// cloud services off.
pub(super) struct Booth<'a> {
    pub(super) words: &'a Words,
    now: LocalTime,
    pub(super) panel: Panel,
    round: u32,
    pub(super) settings: VoiceSettings,
    front: LayoutChanged,
    drives: Vec<Drive>,
    devices: Vec<Device>,
    checks: Checks,
    scores: Scores,
    history: History,
    keyed: BTreeSet<String>,
    langs: Vec<String>,
}

impl<'a> Booth<'a> {
    pub(super) fn new(words: &'a Words, rows: u8, now: LocalTime, place: Place) -> Option<Self> {
        let mut settings = VoiceSettings::from_defaults().ok()?;
        settings.models_dir = place(&words.folder);
        let lang = words.lang();
        let front = LayoutChanged {
            id: LayoutId::new(1),
            iso: lang.iso.clone(),
            name: lang.name,
            rtl: lang.rtl,
        };
        let drive = |(root, mb): (&str, u64)| Drive {
            root: Redacted::new(place(root).into()),
            name: Redacted::new(root.to_owned()),
            free: mb * MB,
        };
        let mut booth = Self {
            words,
            now,
            panel: Panel::new(&settings),
            round: 0,
            settings,
            front,
            drives: DRIVES.map(drive).into(),
            devices: devices(&words.card)?,
            checks: Checks::default(),
            scores: Scores::default(),
            history: History::default(),
            keyed: BTreeSet::new(),
            langs: vec![lang.iso.clone()],
        };
        booth.panel.open();
        booth.click(VoiceClick::Rows(rows));
        let sets = SetTexts {
            lang: lang.iso,
            count: READS,
        };
        booth.click(VoiceClick::Texts(vec![sets]));
        booth.follow();
        let models = words.models();
        booth.holds(models.get(..2)?);
        Some(booth)
    }

    /// What `f` gives on the panel with the facts as they are now.
    fn with<R>(&mut self, f: impl FnOnce(&mut Panel, &Facts<'_>) -> R) -> R {
        let facts = Facts {
            settings: &self.settings,
            front: &self.front,
            drives: &self.drives,
            devices: &self.devices,
            clips: &self.langs,
            checks: &self.checks,
            scores: &self.scores,
            history: &self.history,
            now: self.now,
            again: false,
            dictating: false,
            cloud: services::table().ok().map(|t| Cloud::new(t, false)),
            keyed: &self.keyed,
        };
        f(&mut self.panel, &facts)
    }

    /// The page as it is now, which the panel hears that the ui drew.
    pub(super) fn view(&mut self) -> Option<VoicePanel> {
        let panel = self.with(Panel::view);
        self.round += 1;
        self.panel.told(&VoicePage {
            round: self.round,
            bar: VoiceBar::Hidden,
            panel: panel.clone(),
            place: BarPlace::Above,
            sounds: false,
            mark: None,
        });
        panel
    }

    /// Clicks on what shows now; what the panel asks for beside its new page is left undone.
    pub(super) fn click(&mut self, click: VoiceClick) {
        self.view();
        let round = self.round;
        let act = VoiceAct { round, click };
        self.with(|panel, facts| drop(panel.click(&act, facts)));
    }

    /// Opens the page `tab` from the first one.
    pub(super) fn open(&mut self, tab: VoiceTab) {
        self.click(VoiceClick::Open(tab));
    }

    /// Turns to the last page of what shows.
    pub(super) fn last(&mut self) {
        let count = self.view().map_or(1, |p| p.pages.count);
        for _ in 1..count {
            self.click(VoiceClick::Page { back: false });
        }
    }

    /// The panel hears of the models folder in the settings.
    pub(super) fn follow(&mut self) {
        self.with(|panel, facts| drop(panel.follow(facts)));
    }

    /// The models folder holds the files of `rows` alone.
    pub(super) fn holds(&mut self, rows: &[&Row]) {
        let file = |r: &&Row| ModelFile {
            name: Redacted::new(r.file.clone()),
            bytes: r.bytes,
        };
        let scan = FolderScan {
            folders: Vec::new(),
            files: rows.iter().map(file).collect(),
        };
        self.with(|panel, facts| drop(panel.scanned(Ok(scan), facts)));
        for row in rows {
            let Some(dir) = self.panel.folder().dir() else {
                return;
            };
            let file = dir.join(&row.file);
            let print = Ok(row.print);
            self.with(|panel, facts| drop(panel.printed(&file, row.bytes, print, facts)));
        }
    }

    /// The card passed its check with the best model.
    pub(super) fn checked(&mut self) -> Option<()> {
        let model = self.words.models().first()?.print;
        self.checks = Checks::new(vec![Checked {
            card: CardId::new(CARD)?,
            driver: DRIVER.into(),
            model,
            lang: Some(self.words.iso.clone()),
            verdict: Verdict::Passed { gain: GAIN },
            day: self.now.date,
        }]);
        Some(())
    }

    /// The two dictations are kept.
    pub(super) fn texts(&mut self) {
        let rules = Rules::of(&self.settings, false);
        let now = Stamp::of(&self.now);
        let model = self.words.models().first().map_or("", |r| &r.id);
        let texts = [&self.words.said, &self.words.later];
        for (take, text) in (1_u32..).zip(texts) {
            let kept = Kept {
                take,
                text: Redacted::new(Zeroizing::new(text.clone())),
                lang: self.words.iso.clone(),
                model: Redacted::new(model.to_owned()),
            };
            let at = Stamp {
                unix_ms: now.unix_ms - (2 - i64::from(take)) * MINUTE_MS,
                ..now
            };
            self.history.keep(kept, at, &rules);
        }
    }

    /// Cloud services are on, at the page of the services that holds the neutral one.
    pub(super) fn services(&mut self) {
        self.settings.cloud = true;
        self.open(VoiceTab::Cloud);
        while self.neutral().is_none() {
            let pages = self.view().map(|p| p.pages);
            if pages.is_none_or(|p| p.at + 1 >= p.count) {
                return;
            }
            self.click(VoiceClick::Page { back: false });
        }
    }

    /// The same page with that one ticked.
    pub(super) fn cloud(&mut self) -> Option<()> {
        self.services();
        let row = self.neutral()?;
        self.click(VoiceClick::Row(row));
        Some(())
    }

    /// The row of the neutral service on the page that shows.
    fn neutral(&mut self) -> Option<u8> {
        let own = services::table().ok()?.get(NEUTRAL)?.shown();
        let VoiceSheet::Cloud(sheet) = self.view()?.sheet else {
            return None;
        };
        let at = sheet.rows.iter().position(|r| r.name == own)?;
        u8::try_from(at).ok()
    }

    /// The neutral service is on and is said to have a key, though none exists.
    pub(super) fn keyed(&mut self) -> Option<()> {
        let row = services::table().ok()?.get(NEUTRAL)?;
        let on = ServiceOn::new(self.now.date, row.terms);
        self.settings.services.insert(NEUTRAL.into(), on);
        self.keyed.insert(NEUTRAL.into());
        Some(())
    }
}

/// The processor and the card `card`.
fn devices(card: &str) -> Option<Vec<Device>> {
    let memory = |total_mb| Memory {
        total_mb,
        free_mb: total_mb / 2,
    };
    let cpu = Device {
        kind: DeviceKind::Cpu,
        name: "CPU".into(),
        memory: memory(MEMORY_MB),
        driver: String::new(),
        cores: CORES,
        built_in: false,
    };
    let own = Device {
        kind: DeviceKind::Card(CardId::new(CARD)?),
        name: card.into(),
        memory: memory(CARD_MB),
        driver: DRIVER.into(),
        cores: 0,
        built_in: false,
    };
    Some(vec![cpu, own])
}
