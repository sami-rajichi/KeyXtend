//! A cloud dictation (ADR-0047): a listen-only run from Start, its speech sent at Stop to the service the bar shows,
//! the replies typed once, and a note naming why when none come; the recording stays for Try again and "Use the local
//! model". Nothing moves to another service or model by itself, and once the local model wrote a take it stays here.

use kx_module_api::ports::{BarButton, BarHint, CloudWhy, LocalUse, SpeechAsk, SpeechDone};

use super::acts::local_ask;
use super::net::{self, Engine, Net, Upload};
use super::take::Lang;
use super::{Flow, Look, Out, Phase, RunCall, State, Supply};

impl Flow {
    /// Starts a cloud dictation, listen-only and cut within the service's row; a password box takes the local model,
    /// or the bar says none is ready (edge 10). A pick with no key or newer terms says so and never listens.
    pub(super) fn start_cloud(
        &mut self,
        lang: Lang,
        net: Net,
        supply: &dyn Supply,
        out: &mut Vec<Out>,
    ) {
        let Some(lang) = self.unmasked(lang, supply, out) else {
            return;
        };
        if let Some(why) = net::unfit(&net) {
            return self.show_cloud(why, lang.iso().to_owned(), Some(net.service));
        }
        let ask = SpeechAsk {
            piece_s: net.piece_s,
            ..self.settings.ask(None, None)
        };
        self.open_with(lang, Engine::Cloud(net), ask, out);
    }

    /// Start with the pick waiting for `service`, switched Off (owner, 2026-11-21): the Off note with Open service,
    /// never listening, as a pick with no key; a password box takes the local model.
    pub(super) fn start_off(
        &mut self,
        lang: Lang,
        service: String,
        supply: &dyn Supply,
        out: &mut Vec<Out>,
    ) {
        if let Some(lang) = self.unmasked(lang, supply, out) {
            self.show_cloud(CloudWhy::Off, lang.iso().to_owned(), Some(service));
        }
    }

    /// `lang` back, unless a password box is in front: it takes the local model, or the bar says none is ready (edge
    /// 10).
    fn unmasked(&mut self, lang: Lang, supply: &dyn Supply, out: &mut Vec<Out>) -> Option<Lang> {
        if !self.password() {
            return Some(lang);
        }
        match supply.supply(lang.iso()) {
            Ok(ready) => self.open(lang, ready, out),
            Err(_) => self.show_cloud(CloudWhy::NoLocal, lang.iso().to_owned(), None),
        }
        None
    }

    /// The listen-only run handed its speech over: it goes to the service while the dictation runs, unless no speech
    /// was heard; a note shown since keeps it for the user's act. Once the local model took the take over, this end is
    /// only taken in: nothing is counted, closed or sent.
    pub(super) fn listened(&mut self, done: SpeechDone, supply: &dyn Supply, out: &mut Vec<Out>) {
        self.lit = false;
        let busy = self.busy();
        let Some(take) = self.take.as_mut() else {
            return;
        };
        if take.engine.net().is_none() {
            take.wire = None;
            return;
        }
        if let Some(wire) = take.wire.as_mut() {
            wire.spoken = Some(done);
        }
        if !busy {
            return;
        }
        if !take.heard {
            return self.nothing(false, out);
        }
        self.upload(supply, out);
    }

    /// Sends the held speech to the take's service once its run handed it over: never from a password box, nor from a
    /// take that went to one (edge 19), nor from a box nobody named, which may be one, nor to a service now off,
    /// without its key, or waiting on new terms.
    pub(super) fn upload(&mut self, supply: &dyn Supply, out: &mut Vec<Out>) {
        let (password, silent) = (self.password(), self.look == Look::Silent);
        let Some(take) = self.take.as_mut() else {
            return;
        };
        let (Some(wire), Some(net)) = (take.wire.as_mut(), take.engine.net()) else {
            return;
        };
        self.state = State::Transcribing;
        if wire.spoken.is_none() {
            return;
        }
        if password || take.masked {
            take.masked = true;
            return self.write_local(CloudWhy::NoLocal, supply, out);
        }
        if silent {
            return self.write_local(CloudWhy::Unseen, supply, out);
        }
        let now = supply.cloud(take.lang.iso());
        if let Some(why) = net::blocked(net, now.as_ref(), supply.on(&net.service)) {
            return self.cloud_note(why, out);
        }
        wire.round = wire.round.wrapping_add(1);
        wire.sending = true;
        out.push(Out::Send(Upload {
            take: take.id,
            round: wire.round,
            service: net.service.clone(),
            lang: take.lang.iso().to_owned(),
        }));
        take.pieces.clear();
        // The same service's pick may name another model since Start: the counts and History name the one sent.
        if let Some(now) = now {
            take.engine = Engine::Cloud(now);
        }
    }

    /// Writes the held recording with the language's local model: "Use the local model", a password box, a box nobody
    /// named, or Try again with no cloud pick left; with none ready, the bar shows `none`. The run no longer listens
    /// alone, so the take stays local for good; its side stays only until a hand-over still due comes, so that end is
    /// taken in.
    pub(super) fn write_local(&mut self, none: CloudWhy, supply: &dyn Supply, out: &mut Vec<Out>) {
        let Some(take) = self.take.as_mut() else {
            return;
        };
        let Ok(ready) = supply.supply(take.lang.iso()) else {
            return self.cloud_note(none, out);
        };
        let ask = local_ask(&self.settings, &ready);
        take.engine = Engine::Local(ready);
        take.wire = take.wire.take().filter(|w| w.spoken.is_none());
        take.ask = ask.clone();
        take.redo();
        out.push(take.call(RunCall::Again(ask)));
        self.state = State::Transcribing;
    }

    /// "Use the local model", only while the cloud note lights it.
    pub(super) fn use_local(&mut self, supply: &dyn Supply, out: &mut Vec<Out>) {
        let why = match &self.state {
            State::Note {
                hint:
                    BarHint::Cloud {
                        why,
                        local: LocalUse::Ready,
                    },
                ..
            } => why.clone(),
            _ => return,
        };
        if self.anyway_ok() {
            self.write_local(why, supply, out);
        }
    }

    /// Try again on a cloud dictation: the held speech goes to the service the language picks now, or to its local
    /// model when it picks none, with the Off note when none is ready. A Text bar waits in the take, to come back
    /// should nothing be written.
    pub(super) fn retry(&mut self, supply: &dyn Supply, out: &mut Vec<Out>) {
        let now = self.now();
        let text = self.phase() == Phase::Text;
        // A take the local model wrote never goes back to a service.
        let Some(take) = self.take.as_mut().filter(|t| t.engine.net().is_some()) else {
            return;
        };
        if let Some(wire) = take.wire.as_mut() {
            wire.since = now;
        }
        take.redo();
        if text {
            take.before = Some(std::mem::replace(&mut self.state, State::Transcribing));
        }
        if let Some(net) = supply.cloud(take.lang.iso()) {
            take.engine = Engine::Cloud(net);
            self.upload(supply, out);
        } else {
            let on = take.engine.net().is_some_and(|n| supply.on(&n.service));
            self.write_local(net::left(on), supply, out);
        }
    }

    /// The service switched off, its pick moved or its key removed while a cloud dictation runs: nothing is sent after
    /// it, and the bar says why (edge 9).
    pub(super) fn recheck(&mut self, supply: &dyn Supply, out: &mut Vec<Out>) {
        let Some(take) = self.take.as_ref().filter(|_| self.busy()) else {
            return;
        };
        let Some(net) = take.engine.net() else {
            return;
        };
        let now = supply.cloud(take.lang.iso());
        let Some(why) = net::blocked(net, now.as_ref(), supply.on(&net.service)) else {
            return;
        };
        match self.phase() {
            Phase::Preparing => {
                let (iso, service) = (take.lang.iso().to_owned(), net.service.clone());
                self.end_run(true, out);
                self.take = None;
                self.show_cloud(why, iso, Some(service));
            }
            Phase::Listening => {
                out.push(take.call(RunCall::Stop));
                self.cloud_note(why, out);
            }
            _ => self.cloud_note(why, out),
        }
    }

    /// A cloud note: any upload is dropped and the pieces it told are never typed (edge 6); the recording stays. A text
    /// only the bar held comes back in its place.
    pub(super) fn cloud_note(&mut self, why: CloudWhy, out: &mut Vec<Out>) {
        self.lit = false;
        let front = self.front.iso().to_owned();
        let iso = (self.take.as_ref()).map_or(front, |t| t.lang.iso().to_owned());
        let service = (self.take.as_ref()).and_then(|t| Some(t.engine.net()?.service.clone()));
        if let Some(take) = self.take.as_mut() {
            take.halt(out);
            take.pieces.clear();
        }
        if self.fall_back() {
            return;
        }
        if let Some(take) = self.take.as_mut() {
            take.before = None;
        }
        self.show_cloud(why, iso, service);
    }

    /// Shows the cloud note for `why` about language `iso`, with Try again unless no local model can serve a password
    /// box, and `service` for Open service when its own pages settle the note; `refresh` sets "Use the local model".
    fn show_cloud(&mut self, why: CloudWhy, iso: String, service: Option<String>) {
        let act = (why != CloudWhy::NoLocal).then_some(BarButton::Again);
        let service = service.filter(|_| why.opens());
        let local = LocalUse::Dimmed;
        self.show_note(BarHint::Cloud { why, local }, act, iso);
        if let State::Note { service: about, .. } = &mut self.state {
            *about = service;
        }
    }

    /// "Use the local model" on a cloud note follows the language's local model and the recording held (edge 20).
    pub(super) fn refresh(&mut self, supply: &dyn Supply) {
        let voiced = self.anyway_ok();
        if let State::Note {
            hint: BarHint::Cloud { local, .. },
            iso,
            ..
        } = &mut self.state
        {
            *local = net::local_use(&supply.supply(iso), voiced);
        }
    }
}
