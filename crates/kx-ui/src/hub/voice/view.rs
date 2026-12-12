//! The bar as QML reads it (design "The bar"): each state's words in the keyboard's language, its buttons in one order
//! in every language with the dimmed ones in place, a text with its own direction or dots, a note with its action and,
//! for a note the service's pages settle, its acts under the line, and a service's card warning while the first
//! dictation to it listens and while that service writes it.
//! The gear shows in every state but `hidden`, before the last button.

use super::acts::LOCAL;
use super::chip::{self, Chip};
use super::panel::{self, Panel};
use super::parts::{Button, Hint, Lang, Tone};
use crate::I18n;
use crate::hub::wiped;
use crate::i18n::keys::vars::{MINUTES, SECONDS, SIZE};
use crate::i18n::keys::{
    FACT_WARN, SERVICE_KEY_ICON, VOICE_COPIED, VOICE_DOWNLOAD_SIZE, VOICE_GEAR, VOICE_JOIN,
    VOICE_LISTENING, VOICE_MASK, VOICE_NOTHING, VOICE_TIMER, VOICE_TITLE, VOICE_TRANSCRIBING,
    VOICE_USE_LOCAL, WINDOW_VOICE,
};
use crate::i18n::{SetText, clean};
use kx_module_api::Zeroizing;
use kx_module_api::ports::{
    BarButton, BarHint, BarNote, BarPlace, BarText, CloudWhy, Fact, Listening, LocalUse, VoiceBar,
    VoicePage, VoiceText,
};
use serde::Serialize;

/// The bar with its chip, and the panel, as JSON.
#[derive(Serialize)]
pub(super) struct View {
    round: u32,
    place: BarPlace,
    sounds: bool,
    words: Words,
    bar: Bar,
    mark: Option<Chip>,
    panel: Option<Panel>,
}

/// Qt's marks for the timer's minutes and seconds, which QML fills with `arg`.
const TIMER_MARKS: [&str; 2] = ["%1", "%2"];
/// The id of "Use the local model", which picks its icon.
const LOCAL_ID: &str = "local";

/// The words outside the buttons: the window's and bar's names, the gear's, Copy's once it copied, and the timer
/// with `TIMER_MARKS` in its language's order.
#[derive(Serialize)]
struct Words {
    window: String,
    title: String,
    gear: String,
    copied: String,
    timer: String,
}

/// The bar's state, with its buttons in order.
#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum Bar {
    Hidden,
    #[serde(rename_all = "camelCase")]
    Listening {
        lang: Lang,
        word: String,
        quiet: String,
        elapsed_ms: u32,
        wave_ms: u16,
        hint: Option<String>,
        warn: Option<String>,
        said: String,
        buttons: Vec<Button>,
    },
    Transcribing {
        word: String,
        warn: Option<String>,
        buttons: Vec<Button>,
    },
    Text {
        text: Shown,
        hint: Option<Hint>,
        buttons: Vec<Button>,
    },
    Note {
        hint: Hint,
        mic: bool,
        buttons: Vec<Button>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        acts: Vec<Button>,
    },
}

/// The text on the bar, wiped on drop, or the dots a password box's text shows as.
#[derive(Serialize)]
struct Shown {
    #[serde(serialize_with = "wiped::text")]
    text: Zeroizing<String>,
    rtl: bool,
    arabic: bool,
    masked: bool,
}

/// `page` with every text in `t`; `reads` are Compare's set texts in the list's language, if it shows them, and `warn`
/// the take's card warning, which a Transcribing bar shows.
pub(super) fn of(page: &VoicePage, t: &I18n, reads: &[SetText], warn: Option<&Fact>) -> View {
    View {
        round: page.round,
        place: page.place,
        sounds: page.sounds,
        words: Words {
            window: t.text(WINDOW_VOICE),
            title: t.text(VOICE_TITLE),
            gear: t.text(VOICE_GEAR),
            copied: t.text(VOICE_COPIED),
            timer: timer(t),
        },
        bar: bar(&page.bar, t, warn),
        mark: page.mark.as_ref().map(|m| chip::of(t, m)),
        panel: page.panel.as_ref().map(|p| panel::of(p, t, reads)),
    }
}

/// The timer in `t`'s words, its minutes and seconds left as `TIMER_MARKS`.
fn timer(t: &I18n) -> String {
    let [minutes, seconds] = TIMER_MARKS.map(str::to_owned);
    t.voice_with(VOICE_TIMER, &[(MINUTES, minutes), (SECONDS, seconds)])
}

/// The bar in `t`'s words, Transcribing with the take's card warning `warn`.
fn bar(bar: &VoiceBar, t: &I18n, warn: Option<&Fact>) -> Bar {
    let cancel = || Button::bar(t, BarButton::Cancel);
    // The strongest button last, drawn dark (owner, 2026-11-14).
    let stop = || Button::bar(t, BarButton::Stop).tone(Tone::Primary);
    match bar {
        VoiceBar::Hidden => Bar::Hidden,
        VoiceBar::Listening(l) => listening(l, t, vec![cancel(), stop()]),
        VoiceBar::Transcribing => Bar::Transcribing {
            word: t.text(VOICE_TRANSCRIBING),
            warn: warn.map(|w| t.voice_fact(FACT_WARN, w).text),
            buttons: vec![cancel(), stop().on(false)],
        },
        VoiceBar::Text(text) => text_bar(text, t),
        VoiceBar::Note(note) => note_bar(note, t),
    }
}

/// The Listening state, with the hint while it hears nothing yet and the service's card warning on its first dictation;
/// readers hear the hint or the word, then the warning. `quiet` is the hint's text even while unshown, so the bar holds
/// one width for the take.
fn listening(l: &Listening, t: &I18n, buttons: Vec<Button>) -> Bar {
    let (word, quiet) = (t.text(VOICE_LISTENING), t.text(VOICE_NOTHING));
    let hint = l.nothing.then(|| quiet.clone());
    let warn = l.warn.as_ref().map(|w| t.voice_fact(FACT_WARN, w).text);
    let first = hint.clone().unwrap_or_else(|| word.clone());
    let said = match &warn {
        Some(w) => [first, w.clone()].join(&t.text(VOICE_JOIN)),
        None => first,
    };
    Bar::Listening {
        lang: Lang::of(t, &l.lang),
        word,
        quiet,
        elapsed_ms: l.elapsed_ms,
        wave_ms: l.wave_ms,
        hint,
        warn,
        said,
        buttons,
    }
}

/// The Text state: Copy only for a shown text, Undo insert dimmed once it cannot act, then Close.
fn text_bar(text: &BarText, t: &I18n) -> Bar {
    let (shown, copy) = match &text.text {
        VoiceText::Shown { text, rtl, arabic } => {
            let shown = Shown {
                text: Zeroizing::new(clean(text.expose())),
                rtl: *rtl,
                arabic: *arabic,
                masked: false,
            };
            (shown, Some(Button::bar(t, BarButton::Copy)))
        }
        VoiceText::Masked => {
            let dots = Shown {
                text: Zeroizing::new(t.text(VOICE_MASK)),
                rtl: false,
                arabic: false,
                masked: true,
            };
            (dots, None)
        }
    };
    let undo = Button::bar(t, BarButton::Undo).on(text.undo);
    let buttons = copy
        .into_iter()
        .chain([undo, Button::bar(t, BarButton::Close)]);
    Bar::Text {
        text: shown,
        hint: text.hint.as_ref().map(|h| Hint::of(t, h)),
        buttons: buttons.collect(),
    }
}

/// The Note state: the action it names, a cloud note's local model, then Close; a note the service's own pages settle
/// puts them under its line with Open service, as the Windows 11 info bar does, and keeps Close (owner, 2026-11-20).
fn note_bar(note: &BarNote, t: &I18n) -> Bar {
    let act = note.act.map(|b| action(b, &note.hint, t));
    let (local, open) = match &note.hint {
        BarHint::Cloud { local, why } => (
            use_local(t, *local),
            why.opens().then(|| open_service(t, why)),
        ),
        _ => (Vec::new(), None),
    };
    let close = Button::bar(t, BarButton::Close);
    let mut acts: Vec<Button> = act.into_iter().chain(local).collect();
    let buttons = if let Some(open) = open {
        acts.push(open);
        vec![close]
    } else {
        acts.drain(..).chain([close]).collect()
    };
    Bar::Note {
        hint: Hint::of(t, &note.hint),
        mic: note.mic,
        buttons,
        acts,
    }
}

/// Open service, wearing a key on the key note as it opens the key page (design/voice-cloud.js `noteBar`).
fn open_service(t: &I18n, why: &CloudWhy) -> Button {
    let open = Button::bar(t, BarButton::Service);
    match why {
        CloudWhy::Key => open.icon(SERVICE_KEY_ICON),
        _ => open,
    }
}

/// A note's action `b`; Download names the size of the model it fetches.
fn action(b: BarButton, hint: &BarHint, t: &I18n) -> Button {
    let button = Button::bar(t, b).tone(Tone::Primary);
    match (b, hint) {
        (BarButton::Download, BarHint::NoModel { bytes, .. }) => sized(t, button, *bytes),
        _ => button,
    }
}

/// "Use the local model", dimmed unless one is ready, then Download when none is (edge 20).
fn use_local(t: &I18n, local: LocalUse) -> Vec<Button> {
    let ready = local == LocalUse::Ready;
    let fetch = match local {
        LocalUse::Download { bytes } => Some(sized(t, Button::bar(t, BarButton::Download), bytes)),
        LocalUse::Ready | LocalUse::Dimmed => None,
    };
    let local = Button::new(LOCAL, LOCAL_ID, 0, t.text(VOICE_USE_LOCAL)).on(ready);
    [Some(local), fetch].into_iter().flatten().collect()
}

/// Download `button` naming the size of the `bytes` it fetches.
fn sized(t: &I18n, button: Button, bytes: u64) -> Button {
    let size = (SIZE, t.voice_size(bytes));
    button.labelled(t.voice_with(VOICE_DOWNLOAD_SIZE, &[size]))
}
