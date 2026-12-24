//! What the keyboard and the box tell: pieces, focus and clicks, and what the tracker hands back to learn or read. A
//! password box, or prediction turned off, follows nothing, the kind the watch or a read sees wins over a late focus
//! event, and on a panel's line the box counts for nothing.

use super::Actor;
use super::store::Blob;
use crate::pack::Pack;
use crate::score::knows;
use crate::track::{Address, Told};
use kx_module_api::ports::{FieldChange, FieldKind, Piece};

impl Actor {
    /// Follows one piece the keyboard typed, learning the address a domain chip's text completes and marking the token
    /// a saved pick's text lands in; true, as the lane changes. On a line the piece went to the app, so nothing changes.
    pub(super) fn typed(&mut self, seed: Option<&Pack<'_>>, piece: &Piece) -> bool {
        self.stats.pieces += 1;
        if !self.line.is_app() {
            return false;
        }
        self.nudge();
        self.menu.key();
        self.hold = false;
        let (landed, saved) = (self.landed(piece), self.echoed(piece));
        if self.following() {
            let told = self.tracker.typed(piece, &|w: &str| knows(seed, w));
            if told.contains(&Told::Read) {
                self.caret.lost();
            } else {
                self.caret.explained(self.ports.clock.now());
            }
            if saved {
                self.tracker.mark_saved();
            }
            self.act(seed, told);
            if landed {
                self.keep_email();
            }
        }
        true
    }

    /// True when `piece` is the text of the domain chip sent last; any piece but an erase ends that wait.
    fn landed(&mut self, piece: &Piece) -> bool {
        if *piece == Piece::Erase {
            return false;
        }
        let sent = self.domain.take();
        matches!(piece, Piece::Text(text) if sent.as_ref() == Some(text))
    }

    /// Focus moved: leaving the box learns its open email, unless the watch already sees another kind of box, which
    /// drops the token. A new box, or the same one turned into another kind, clears the blind mark, resets the tracker and is
    /// read when it is a text box; the same box told again as it was changes nothing.
    pub(super) fn focus(&mut self, seed: Option<&Pack<'_>>, change: FieldChange) -> bool {
        if !self.line.is_app() {
            self.note_box(change);
            return false;
        }
        let left = self.tracker.leaves(change);
        if !left && change.kind == self.kind {
            return false;
        }
        self.stats.boxes += 1;
        self.keep_email();
        self.blind = false;
        self.caret.lost();
        self.kind = change.kind;
        self.menu.key();
        self.hold = false;
        self.domain = None;
        let told = if left {
            self.tracker.focus(change)
        } else {
            self.tracker.reset()
        };
        if self.following() {
            self.act(seed, told);
        } else {
            self.tracker.reset();
        }
        true
    }

    /// A press outside our windows, or a caret that moved without our keys, learns the open email, then ends the word and
    /// reads the box again.
    pub(super) fn clicked(&mut self, seed: Option<&Pack<'_>>) -> bool {
        self.stats.clicks += 1;
        self.nudge();
        self.menu.key();
        self.keep_email();
        self.end_word(seed);
        true
    }

    /// The user acted, so the watch looks once more at a box the system did not name; never with prediction off.
    fn nudge(&mut self) {
        if self.settings.on
            && let Some(run) = self.ports.field.as_mut()
        {
            run.nudge();
        }
    }

    /// Learns the open token's email, told once, when learning: the user left it, or a domain chip completed it. A box
    /// the watch already sees as another kind drops the token first.
    pub(super) fn keep_email(&mut self) {
        if !self.learning() {
            return;
        }
        if let Some(address) = self.tracker.email() {
            self.learn_email(&address);
        }
    }

    /// Ends the word unlearned, then reads the box again when it is followed.
    pub(super) fn end_word(&mut self, seed: Option<&Pack<'_>>) {
        let told = self.drop_word();
        if self.following() {
            self.act(seed, told);
        }
    }

    /// Ends the word unlearned and drops a domain pick still waiting, while a saved one waits for its text; gives what
    /// the tracker asks for.
    pub(super) fn drop_word(&mut self) -> Vec<Told> {
        self.hold = false;
        self.domain = None;
        self.tracker.reset()
    }

    /// True when the tracker follows: prediction is on, on a panel's line or in a box the watch sees now as no password
    /// box.
    pub(super) fn following(&mut self) -> bool {
        self.moved();
        self.settings.on && (!self.line.is_app() || self.kind != FieldKind::Password)
    }

    /// Learns, saves an email or reads, as the tracker asks.
    pub(super) fn act(&mut self, seed: Option<&Pack<'_>>, told: Vec<Told>) {
        for item in told {
            match item {
                Told::Learn { word, context } => {
                    self.learn_word(seed, word.expose(), context.expose());
                }
                Told::Email(address) => self.learn_email(&address),
                Told::Read => self.read(seed),
            }
        }
    }

    /// Reads at most `context_words` words before the cursor of a text box the watch still sees; a read with no text
    /// counts as no context and leaves the box blind, one with text heals it, and another kind the read saw wins. A
    /// line is read from its own text.
    pub(super) fn read(&mut self, seed: Option<&Pack<'_>>) {
        if !self.settings.on {
            return;
        }
        if !self.line.is_app() {
            self.read_line(seed);
            return;
        }
        if self.moved() || !self.kind.reads() {
            return;
        }
        let Some(run) = self.ports.field.as_mut() else {
            return;
        };
        let read = run.before_cursor(self.settings.context_words);
        self.stats.reads += 1;
        let text = match read {
            Ok(read) if self.seen(read.kind) => return,
            Ok(read) => read.text,
            Err(error) => {
                tracing::debug!(%error, "the focused box was not read");
                None
            }
        };
        self.blind = text.is_none();
        if self.moved() {
            return;
        }
        let text = text.as_ref().map(|t| t.expose().as_str());
        self.tracker.read(text, &|w: &str| knows(seed, w));
    }

    /// True when finished words and emails are learned: prediction and learning are on, in a text box the watch still
    /// sees, and on no panel's line.
    fn learning(&mut self) -> bool {
        self.line.is_app() && self.learns() && !self.moved() && self.kind == FieldKind::Text
    }

    /// True when prediction and learning are on.
    pub(super) fn learns(&self) -> bool {
        self.settings.on && self.settings.learn
    }

    /// True when the watch already sees another kind of box, and no text box, while its focus event is still on its
    /// way: that kind wins at once, and tracking stops. A panel's line never moves.
    pub(super) fn moved(&mut self) -> bool {
        if !self.line.is_app() {
            return false;
        }
        let seen = self.ports.field.as_ref().map_or(self.kind, |r| r.kind());
        self.seen(seen)
    }

    /// True when `seen`, the kind the platform saw, is another kind than the box followed and no text box: it wins,
    /// and tracking stops.
    pub(super) fn seen(&mut self, seen: FieldKind) -> bool {
        let moved = seen != FieldKind::Text && seen != self.kind;
        if moved {
            self.kind = seen;
            self.tracker.reset();
        }
        moved
    }

    /// Learns `word` after `context` today, when learning.
    fn learn_word(&mut self, seed: Option<&Pack<'_>>, word: &str, context: &[String]) {
        if !self.learning() {
            return;
        }
        let Some(learner) = self.learner.as_mut() else {
            return;
        };
        let context: Vec<&str> = context.iter().map(String::as_str).collect();
        learner.learn(seed, word, &context, self.ports.days.today());
        self.stats.learned += 1;
        self.changed(Blob::Learned);
    }

    /// Puts `address` first in the known emails, when learning. The one it replaces goes if the last learn added it
    /// new, as a domain chip's landing does, and a token's address counts once.
    fn learn_email(&mut self, address: &Address) {
        if !self.learning() {
            return;
        }
        let email = address.email.expose();
        let fresh = !self.emails.knows(email);
        let taught = self.taught.take();
        if let Some(over) = address
            .over
            .as_ref()
            .filter(|o| taught.as_ref() == Some(*o))
        {
            self.emails.remove(over.expose());
        }
        if self.emails.add(email, self.email_cfg.max_emails) {
            if address.over.is_none() {
                self.stats.emails += 1;
            }
            self.changed(Blob::Emails);
        }
        self.taught = fresh.then(|| address.email.clone());
    }
}
