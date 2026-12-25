//! The dictation bar and the Voice panel as the book's pictures show them. Each page is drawn by the panel's own state
//! (`kx_mod_voice::panel`) from made-up facts, so it holds what the product shows there; what a click asks for beside a new
//! view is dropped, so no microphone, file, key, card or service is ever near it. kx-ui's texts test takes in this file too
//! and writes the same pages for the Qt Quick tests (`qmltest/fixtures/bookvoice.js`).

#[path = "booth.rs"]
mod booth;

use booth::Booth;
use kx_mod_voice::VoiceSettings;
use kx_mod_voice::models::{self, Row};
use kx_module_api::ports::{
    BarButton, BarHint, BarMark, BarNote, BarPlace, BarText, CloudButton, DevicePick, Hundredths,
    Listening, LocalTime, PanelButton, VoiceBar, VoiceClick, VoiceLang, VoicePage, VoicePanel,
    VoiceSheet, VoiceTab, VoiceText,
};
use kx_module_api::{Redacted, Zeroizing, is_arabic};

/// How long the bar has listened, which its timer counts on from.
const HEARD_MS: u32 = 7_000;
/// The model that a picture ticks, by its place in the language's order: the second row of a page in each, and nobody's best.
const TICKED: usize = 5;
/// The first of the two models that Compare has: its name is longer than the line at the foot, so the picture can begin
/// between the two.
const COMPARED: &str = "cohere-2-nano-q8";
/// The service that no name stands for.
const NEUTRAL: &str = "custom";
/// The characters of a key that nobody has: only their dots are drawn.
const DOTS: u32 = 24;
/// How this system writes a made-up path, which the pictures show as Windows does: the panel takes only a path of its
/// own system's kind.
pub type Place = fn(&str) -> String;

/// The made-up drives and their room.
const DRIVES: [(&str, u64); 2] = [(r"C:\", 40_000), (r"D:\", 512_000)];
/// The made-up PC: its processor's real cores, its memory and its card's, and the card's driver.
const CORES: u16 = 6;
const MEMORY_MB: u32 = 32_768;
const CARD_MB: u32 = 8_192;
const DRIVER: &str = "1.0";
const CARD: &str = "Vulkan0";
/// How many times faster than the processor that card was in its check.
const GAIN: Hundredths = Hundredths(600);
/// The texts that Compare has in each language.
const READS: u8 = 5;
/// A minute, by which one kept text is older than the next.
const MINUTE_MS: i64 = 60_000;

/// What the pictures of one language say: the language as Windows names it, the text of one dictation and of a later one,
/// the made-up card and the models folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    /// Its ISO 639 code.
    pub iso: String,
    /// Its name.
    pub name: String,
    /// One text.
    pub said: String,
    /// The text after it.
    pub later: String,
    /// The card.
    pub card: String,
    /// The models folder.
    pub folder: String,
}

impl Words {
    fn lang(&self) -> VoiceLang {
        let arabic = is_arabic(&self.name);
        VoiceLang {
            name: self.name.clone(),
            iso: self.iso.clone(),
            rtl: arabic,
            arabic,
        }
    }

    /// The models that know the language, the best first.
    fn models(&self) -> Vec<&'static Row> {
        let table = models::table().ok();
        table.map_or_default(|t| t.order(&self.iso).rows)
    }
}

/// The view that `shows` names, `rows` to a page of the panel and all of it from `now`, its folders at their `place`;
/// none for another name.
#[must_use]
pub fn page(
    shows: &str,
    words: &Words,
    rows: u8,
    now: LocalTime,
    place: Place,
) -> Option<VoicePage> {
    let bar = bar(shows, words);
    let panel = match bar {
        Some(_) => None,
        None => Some(panel(shows, Booth::new(words, rows, now, place)?)?),
    };
    let listens = matches!(bar, Some(VoiceBar::Listening(_)));
    let best = words.models().first().map(|r| r.short.clone());
    Some(VoicePage {
        round: 0,
        bar: bar.unwrap_or(VoiceBar::Hidden),
        panel,
        place: BarPlace::Above,
        sounds: false,
        mark: best
            .filter(|_| listens)
            .map(|name| BarMark::Device(Redacted::new(name))),
    })
}

/// The bar that `shows` names: at work, without a model, or after a dictation.
fn bar(shows: &str, words: &Words) -> Option<VoiceBar> {
    let lang = words.lang();
    match shows {
        "listens" => {
            let settings = VoiceSettings::from_defaults().ok()?;
            Some(VoiceBar::Listening(Listening {
                lang,
                elapsed_ms: HEARD_MS,
                nothing: false,
                wave_ms: settings.wave_ms,
                warn: None,
            }))
        }
        "no-model" => {
            let bytes = words.models().first()?.bytes;
            Some(VoiceBar::Note(BarNote {
                hint: BarHint::NoModel { lang, bytes },
                act: Some(BarButton::Download),
                mic: false,
            }))
        }
        "typed" => {
            let text = VoiceText::Shown {
                text: Redacted::new(Zeroizing::new(words.said.clone())),
                rtl: lang.rtl,
                arabic: lang.arabic,
            };
            Some(VoiceBar::Text(BarText {
                text,
                hint: None,
                undo: true,
            }))
        }
        _ => None,
    }
}

/// The page of the panel in `booth` that `shows` names, after the clicks that lead there.
fn panel(shows: &str, mut booth: Booth<'_>) -> Option<VoicePanel> {
    match shows {
        "home" => {}
        "ask" | "models" | "file" | "compare" => own_models(&mut booth, shows)?,
        "device" => {
            booth.checked()?;
            booth.open(VoiceTab::Device);
            booth.click(VoiceClick::Row(2));
        }
        "history" => {
            booth.texts();
            booth.open(VoiceTab::History);
            booth.click(VoiceClick::Row(1));
        }
        "options" => {
            booth.settings.silence_stop = true;
            booth.open(VoiceTab::Options);
        }
        "cloud" | "service" | "card" | "key" => service(&mut booth, shows)?,
        _ => return None,
    }
    booth.view()
}

/// Leads `booth` to the page that `shows` names of those about the models on this PC.
fn own_models(booth: &mut Booth<'_>, shows: &str) -> Option<()> {
    let words = booth.words;
    let all = words.models();
    match shows {
        "ask" => {
            booth.settings.models_dir.clear();
            booth.follow();
            booth.open(VoiceTab::Models);
            booth.click(VoiceClick::Row(0));
            booth.click(VoiceClick::Button(PanelButton::Download));
        }
        "compare" => {
            let first = all.iter().position(|r| r.id == COMPARED)?;
            booth.holds(all.get(first..first + 2)?);
            booth.settings.device = DevicePick::CPU.into();
            booth.open(VoiceTab::Compare);
        }
        _ => {
            let there = [*all.get(TICKED - 1)?, *all.get(TICKED)?];
            let [used, next] = there;
            // One picture ticks a model that is still to come, the other one whose file is there.
            booth.holds(&there[..if shows == "file" { 2 } else { 1 }]);
            let picks = &mut booth.settings.picks;
            picks.insert(words.iso.clone(), used.id.clone());
            booth.open(VoiceTab::Models);
            let ticked = row_of(&booth.view()?.sheet, &next.name)?;
            booth.click(VoiceClick::Row(ticked));
        }
    }
    Some(())
}

/// Leads `booth` to the page that `shows` names of those about cloud services.
fn service(booth: &mut Booth<'_>, shows: &str) -> Option<()> {
    match shows {
        "cloud" => booth.services(),
        "card" => {
            booth.cloud()?;
            booth.click(VoiceClick::Service(CloudButton::On));
            booth.last();
        }
        "key" => {
            booth.keyed()?;
            booth.cloud()?;
            booth.click(VoiceClick::Service(CloudButton::Lines));
            booth.panel.dots(NEUTRAL, DOTS);
        }
        _ => booth.cloud()?,
    }
    Some(())
}

/// The place on `sheet`, a page of models, of the one called `name`.
fn row_of(sheet: &VoiceSheet, name: &str) -> Option<u8> {
    let VoiceSheet::Models(sheet) = sheet else {
        return None;
    };
    let at = sheet.rows.iter().position(|r| r.name.expose() == name)?;
    u8::try_from(at).ok()
}
