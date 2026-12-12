//! Compare's first page as QML reads it: what to do, the set texts by their kind titles with the picked one in full,
//! the download line, the find row over its picks and where they send the voice, then the ticked of its models on
//! their device beside the Summary and Start, or what to do now beside them with Cancel while its microphone opens or
//! reads.

use super::acts::{COMPARE, TEXT};
use super::cloud;
use super::lists::compare_page;
use super::panel::{Cx, Page, Sheet};
use super::parts::{Button, Tone};
use super::sheets::find;
use crate::i18n::SetText;
use crate::i18n::keys::vars::{ALL, DEVICE, TICKED};
use crate::i18n::keys::{
    VOICE_FETCH_FIRST, VOICE_INTRO, VOICE_INTRO_FREE, VOICE_READ_LIST, VOICE_RECORDING,
    VOICE_START, VOICE_TICKED_OF,
};
use kx_module_api::ports::{
    CompareMic, ComparePick, DeviceLabel, FindRow, PanelButton, ServiceName,
};

/// Compare's first page as the module gives it.
pub(super) struct Ready<'a> {
    pub(super) models: u16,
    pub(super) device: &'a DeviceLabel,
    pub(super) mic: CompareMic,
    pub(super) picks: &'a [ComparePick],
    pub(super) find: Option<&'a FindRow>,
    pub(super) send: &'a [ServiceName],
    pub(super) text: Option<u8>,
    pub(super) missing: bool,
}

/// The page `r` shows: only reading asks to read, Start dims with no tick, the texts hold still once the microphone
/// opens, and the download line shows while a model on this PC is missing. The footer holds the count or the ask to
/// read, so the page keeps a list's height, and the Summary while a set text shows.
pub(super) fn page(cx: &Cx<'_>, r: &Ready<'_>) -> Page {
    let t = cx.t;
    let ticked = cx.panel.ticked;
    let closed = r.mic == CompareMic::Closed;
    let (texts, shown) = texts(cx, r.text, closed);
    let intro = if shown.is_some() {
        VOICE_INTRO
    } else {
        VOICE_INTRO_FREE
    };
    let sheet = Sheet::Ready {
        intro: t.text(intro),
        texts,
        list: t.text(VOICE_READ_LIST),
        pick: shown.and(r.text),
        text: shown.map(|s| s.text.clone()),
        fetch: r.missing.then(|| t.text(VOICE_FETCH_FIRST)),
        find: r.find.map(|f| find::of(cx, f, r.picks.is_empty())),
        picks: r.picks.iter().map(|p| cloud::pick(t, p)).collect(),
        send: cloud::send(t, r.send),
    };
    let mut page = compare_page(cx, cx.for_lang(), sheet);
    page.line = Some(foot_line(cx, r));
    let start = Button::new(COMPARE, "", 0, t.text(VOICE_START)).on(ticked > 0);
    let summary = shown.map(|_| cx.button(PanelButton::Summary));
    let go = if closed {
        start.tone(Tone::Primary)
    } else {
        cx.button(PanelButton::Cancel)
    };
    page.foot = summary.into_iter().chain([go]).collect();
    page
}

/// The footer's line: what to do now while the microphone reads, else the ticked of all its models on their device.
fn foot_line(cx: &Cx<'_>, r: &Ready<'_>) -> String {
    let t = cx.t;
    if r.mic == CompareMic::Reading {
        return t.text(VOICE_RECORDING);
    }
    let args = [
        (TICKED, cx.panel.ticked.to_string()),
        (ALL, r.models.to_string()),
        (DEVICE, cx.device(r.device)),
    ];
    t.voice_with(VOICE_TICKED_OF, &args)
}

/// The list's texts as chips by their kind titles, acting while `closed`, and the one at `at`; none when no text
/// stands there.
fn texts<'a>(cx: &Cx<'a>, at: Option<u8>, closed: bool) -> (Vec<Button>, Option<&'a SetText>) {
    let Some(shown) = at.and_then(|at| cx.reads.get(usize::from(at))) else {
        return (Vec::new(), None);
    };
    let chip = |(s, at): (&SetText, i32)| Button::new(TEXT, "", at, s.kind.clone()).on(closed);
    (cx.reads.iter().zip(0..).map(chip).collect(), Some(shown))
}
