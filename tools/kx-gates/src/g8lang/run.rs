//! `g8 lang` on Windows: G8's cold start with an Arabic layout in front through its own target-window, then the
//! language switches, one look change in Settings and the clipboard panel, each read after a settle, and last the check
//! pass, whose UI Automation reads no measured step sees. The owner's layout comes back at the end, even on a panic.

use std::path::Path;

use kx_mod_keyboard::Role;
use kx_module_api::ports::LayoutId;
use kx_platform_windows::WinLayouts;
use serde_json::{Value, json};

use super::check::{self, Checked, Wants};
use super::judge::{self, Ran};
use super::plan::{plan, rotate};
use super::{LANG, Own, WinTarget, installed, said, switched};
use crate::apps::{Ctx, Opened};
use crate::clippanel::Panel;
use crate::copyend::Ended;
use crate::g8start::{self, Held, Started};
use crate::keymap::Reader;
use crate::out::say;
use crate::proc::Memory;
use crate::product::{self, Keyboard};
use crate::setlook::{self, Route};
use crate::win::sleep_ms;
use crate::{board, g8, keystate, uilook, walk};

/// What reads memory after a step, printing it under the step's name.
type Read<'a> = &'a dyn Fn(&str) -> Result<Memory, String>;

/// Runs `g8 lang`: each layout it needs, and the names the check pass expects of its keys, are found before anything
/// changes, and the owner's layout comes back at the end. The result line is the summary, with the copy's end and the
/// layouts.
pub fn lang(ctx: &Ctx) -> Result<Value, String> {
    let l = &ctx.cfg.g8_lang;
    let ar = installed(&WinLayouts, &ctx.cfg.g8.arabic, LANG)?;
    let each = l
        .langs
        .iter()
        .map(|code| installed(&WinLayouts, code, LANG));
    let ids = each.collect::<Result<Vec<_>, _>>()?;
    let wants = check::both(&ids, walk::char_keys_in)?;
    let (own, program) = (WinTarget::of(ctx), ctx.cfg.program(&ctx.cfg.g8.program));
    let (mut back, w) = switched(&own, ar)?;
    let got = started(ctx, &own, &w, &ids, &wants, &program);
    own.close(w);
    let (end, came) = back.now();
    let (ran, copy) = got.map_err(|e| format!("{e}; {}", said(came)))?;
    let mut v = judge::summary(l, &ran);
    v["keyboard"] = json!(product::NAME);
    v["program"] = json!(program);
    v["copy"] = copy.line();
    v["layout"] = json!(ar.to_string());
    v["layout_end"] = json!(end.map(|id| id.to_string()));
    v["layout_back"] = json!(came);
    v["pass"] = judge::verdict(l, &ran, copy.ok() && came);
    Ok(v)
}

/// Starts `program` cold with `w` in front and reads it through each step, the check pass against `wants`; its copy
/// is ended either way, even on a panic.
fn started(
    ctx: &Ctx,
    own: &WinTarget,
    w: &Opened,
    ids: &[LayoutId],
    wants: &Wants,
    program: &Path,
) -> Result<(Ran, Ended), String> {
    let s = g8start::start(ctx, program, &[], None).map_err(String::from)?;
    let s = Held::new(ctx, s);
    let pid = s.process.pid();
    say!("G8 {LANG}: started {} (pid {pid})", program.display());
    let ran = steps(ctx, own, w, ids, wants, &s);
    let copy = s.end();
    let ran = ran.map_err(|e| g8start::broke(&e, None, 0, Some(&copy)))?;
    Ok((ran, copy))
}

/// The Arabic cold reading once warm, then with `w` in front: the reading before the switches, each switch to `ids`,
/// the look change and the clipboard panel, each read after `[g8_lang] settle_ms`; then the check pass against `wants`.
fn steps(
    ctx: &Ctx,
    own: &WinTarget,
    w: &Opened,
    ids: &[LayoutId],
    wants: &Wants,
    s: &Started,
) -> Result<Ran, String> {
    let l = &ctx.cfg.g8_lang;
    let mut read = |step: &str| -> Result<Memory, String> {
        sleep_ms(l.settle_ms);
        let m = s.process.memory()?;
        say!("{}", judge::reading(step, m));
        Ok(m)
    };
    let (cold, _) = g8::warm(ctx, s)?;
    say!("{}", judge::reading(judge::COLD, cold));
    own.front(w)?;
    let before = read(judge::BEFORE)?;
    let switches = rotate(own, w, ids, &plan(ids.len(), l.switches), &mut read)?;
    let mut theme_back = true;
    let look = looked(ctx, &read, &|| own.front(w), &mut theme_back);
    let clip = clipped(ctx, &read);
    let checks = checked(ctx, own, w, ids, wants);
    Ok(Ran {
        cold,
        before,
        switches,
        look,
        theme_back,
        clip,
        checks,
    })
}

/// One look change and back in Settings, `back` bringing the run's window to the front after Close; read before, with
/// Settings open on Look, after, and after the give-back wait that starts as Settings goes. `theme_back` says whether
/// the owner's theme is.
fn looked(
    ctx: &Ctx,
    read: Read,
    back: &dyn Fn() -> Result<(), String>,
    theme_back: &mut bool,
) -> Result<[Memory; 4], String> {
    let ui = uilook::running()?;
    let owner = ui.theme.clone();
    let cards = setlook::change(&setlook::themes()?, &owner)?;
    let reader = Reader::new()?;
    let route = Route::new(ctx, &reader)?;
    let [before, open, changed, given] = judge::LOOK;
    let was = read(before)?;
    let mut on_look = Err(format!("no {open} reading"));
    let picked = route.pick(
        &cards,
        &owner,
        &mut || read(open).map(|m| on_look = Ok(m)),
        back,
    );
    *theme_back = picked.theme_back;
    picked.result()?;
    let (on_look, now) = (on_look?, read(changed)?);
    sleep_ms(ctx.cfg.g8_lang.look_give_ms(&ui));
    Ok([was, on_look, now, read(given)?])
}

/// The clipboard panel opened and shut once with the keyboard's clip key; read before, open, and after its close and
/// the give-back wait. A panel left open is shut even when a step failed.
fn clipped(ctx: &Ctx, read: Read) -> Result<[Memory; 3], String> {
    let l = &ctx.cfg.g8_lang;
    let give_ms = l.clip_give_ms(&uilook::running()?);
    let (panel, reader) = (Panel::new(ctx, l.panel_wait_ms)?, Reader::new()?);
    let key = board::id_of(Role::Clip)?;
    let [before, open, given] = judge::CLIP;
    let was = read(before)?;
    let opened = product::invoke(&reader, &key)
        .and_then(|()| panel.wait(true))
        .and_then(|()| read(open));
    let shut = match panel.window() {
        Some(_) => product::restore(&reader, &key).and_then(|()| panel.wait(false)),
        None => Ok(()),
    };
    let now = match (opened, shut) {
        (Ok(now), Ok(())) => now,
        (o, s) => {
            return Err([o.err(), s.err()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("; "));
        }
    };
    sleep_ms(give_ms);
    Ok([was, now, read(given)?])
}

/// The check pass: `w` asks for each of `ids` in turn and, after `[g8_lang] settle_ms`, the keyboard's
/// character keys are read to see which of those layouts they name, as `wants` names them in Caps Lock's state then.
fn checked(
    ctx: &Ctx,
    own: &WinTarget,
    w: &Opened,
    ids: &[LayoutId],
    wants: &Wants,
) -> Result<Vec<Checked>, String> {
    let (reader, kb) = (Reader::new()?, Keyboard::find()?);
    own.front(w)?;
    let mut got = Vec::with_capacity(ids.len());
    for (i, &want) in ids.iter().enumerate() {
        own.ask(w, want)?;
        sleep_ms(ctx.cfg.g8_lang.settle_ms);
        // Read through `w`, in front: this console thread takes no keys, so its own Caps Lock state can be stale.
        let caps = keystate::caps_on(w.hwnd)?;
        let shown = check::shown(&reader.walk(kb.hwnd)?, check::in_state(wants, caps), want);
        got.push(Checked {
            check: i + 1,
            want,
            shown,
        });
    }
    Ok(got)
}
