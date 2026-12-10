//! The module's actor: it follows the keyboard's pieces and the focused box, tells the lane, types picks through the
//! keyboard, learns, and saves the learned words and emails. A plain struct driven by messages, plus a thread loop
//! that keeps the language in front's pack parsed once per switch.

mod asks;
mod lang;
mod line;
mod load;
mod notebook;
mod notes;
mod picks;
mod stats;
mod store;
mod typing;

use crate::days::Days;
use crate::email::{EmailConfig, Emails, Saved};
use crate::lane::Chips;
use crate::learn::{LearnConfig, Learner};
use crate::menu::Menu;
use crate::pack::Pack;
use crate::score::ScoreConfig;
use crate::settings::PredictSettings;
use crate::track::{Show, Tracker};
use kx_module_api::ports::{
    ChipPicked, FieldChange, FieldConfig, FieldKind, FieldRun, FieldWatch, LayoutId, PanelLine,
    Piece, SealedStore, Suggested, TypingMode, WordPacks, WordsAsk,
};
use kx_module_api::{Bus, Clock, Redacted, Secret, SettingsHandle};
use line::Line;
use stats::Stats;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;
use store::Saves;

pub use load::OTHER_LANGUAGE;
use notes::Notes;
pub use stats::STOPPED_LINE;
pub use store::{ASIDE_SUFFIX, EMAILS_BLOB, aside_blob, emails_blob, learned_blob};

/// A message for the actor, from the bus, the box or the module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The keyboard typed a piece.
    Typed(Piece),
    /// The keyboard's latches changed.
    Mode(TypingMode),
    /// The keyboard shows layout `id` in language `iso`.
    Lang {
        /// The layout; the same one told again changes nothing.
        id: LayoutId,
        /// The language, as `LangLabel::iso` names it.
        iso: String,
        /// Its name for the user, as `LayoutChanged::name` gives it.
        name: String,
    },
    /// A press landed on our windows (true) or elsewhere.
    Pressed(bool),
    /// A chip was tapped.
    Picked(ChipPicked),
    /// The menu, the list or a control chip was tapped.
    Ask(WordsAsk),
    /// The mouse module asks whether presses are wanted.
    PressesAsk,
    /// Focus moved.
    Focus(FieldChange),
    /// The keyboard tells the line it aims at.
    Line(PanelLine),
    /// The notebook's emails, which replace the last set.
    Saved(Vec<Secret>),
    /// The chips the top bar's hidden parts free past `[predict] chips`.
    Room(u8),
    /// The module stops.
    Quit,
}

/// What the loop does after a message.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Flow {
    /// Go on with the same pack.
    Go,
    /// The language changed: close the pack, then open the new one.
    Switch,
    /// The actor is done.
    Quit,
}

/// The actor's ports, from the module's start or a test.
pub struct Ports {
    /// The bus, limited to the module's grants.
    pub bus: Bus,
    /// Monotonic time, for the save timers.
    pub clock: Arc<dyn Clock>,
    /// The day number, for the learner.
    pub days: Arc<dyn Days>,
    /// The word packs.
    pub packs: Arc<dyn WordPacks>,
    /// The sealed store for the learned words and emails.
    pub store: Arc<dyn SealedStore>,
    /// The module's own settings, for Pause and Off.
    pub handle: SettingsHandle,
    /// The focused box's watch; none when it did not start.
    pub field: Option<Box<dyn FieldRun>>,
}

/// Starts a watch of the focused box with `cfg` that tells `tx`; `None`, logged, when the platform refuses.
pub fn watch(
    field: &dyn FieldWatch,
    cfg: FieldConfig,
    tx: &Sender<Msg>,
) -> Option<Box<dyn FieldRun>> {
    let tx = tx.clone();
    let tell = Box::new(move |change| {
        // Only a stopped actor misses this, and its watch goes with it.
        let _ = tx.send(Msg::Focus(change));
    });
    field
        .watch(cfg, tell)
        .inspect_err(|error| tracing::warn!(%error, "the focused box cannot be watched"))
        .ok()
}

/// The prediction module's runtime: one per start, on its own thread.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Each flag is one fact kept between messages: a blind box, the emails loaded, a held lane, presses wanted."
)]
pub struct Actor {
    ports: Ports,
    /// The settings, with `on` and `learn` as the menu last set them.
    settings: PredictSettings,
    score_cfg: ScoreConfig,
    learn_cfg: LearnConfig,
    email_cfg: EmailConfig,
    /// The layout in front, its language as the layout names it, the code of its words (the pack serving it, else the
    /// same), and its name for notices.
    layout: Option<LayoutId>,
    iso: String,
    code: String,
    lang_name: String,
    kind: FieldKind,
    /// The text box gave no text or could not tell an end, so it confirms no erase until a read gives text or focus
    /// moves to another box.
    blind: bool,
    mode: TypingMode,
    /// What the lane follows: the app's box, or the panel's line the keyboard tells.
    line: Line,
    tracker: Tracker,
    learner: Option<Learner>,
    /// The known emails, and whether they are loaded: only while prediction is on, or while a refused save keeps them.
    emails: Emails,
    emails_loaded: bool,
    /// The notebook's emails, in memory only while prediction is on, and the text a saved pick sent, until the keyboard
    /// tells it.
    saved: Saved,
    noted: Option<Secret>,
    menu: Menu,
    /// The email forget mode just removed, with its place, for its Undo chip.
    lost: Option<(usize, Redacted<String>)>,
    /// The lane's round, its chips and what the tracker showed for them, and the chips freed past `[predict] chips`.
    round: u32,
    chips: Chips,
    show: Option<Show>,
    extra: u8,
    /// The lane stays empty until the next piece, click or focus: a pick was sent and the keyboard has not told it, or
    /// a selection refused one.
    hold: bool,
    /// The text of the domain chip sent last, until the keyboard tells it; its address is learned then.
    domain: Option<Redacted<String>>,
    /// The address the last learn added new, which a later address of the same token replaces.
    taught: Option<Redacted<String>>,
    /// The last lane told, for `Again`.
    last: Option<Suggested>,
    /// The last `PressesWanted` told.
    pressing: bool,
    saves: Saves,
    notes: Notes,
    stats: Stats,
}

impl Actor {
    /// An actor with no language yet; it reads the time and the day from its ports.
    #[must_use]
    pub fn new(ports: Ports, settings: &PredictSettings) -> Self {
        Self {
            ports,
            score_cfg: settings.score_config(),
            learn_cfg: settings.learn_config(),
            email_cfg: settings.email_config(),
            layout: None,
            iso: String::new(),
            code: String::new(),
            lang_name: String::new(),
            kind: FieldKind::None,
            blind: false,
            mode: TypingMode::default(),
            line: Line::default(),
            tracker: Tracker::new(settings.track_config()),
            learner: None,
            emails: Emails::default(),
            emails_loaded: false,
            saved: Saved::default(),
            noted: None,
            menu: Menu::default(),
            lost: None,
            round: 0,
            chips: Chips::default(),
            show: None,
            extra: 0,
            hold: false,
            domain: None,
            taught: None,
            last: None,
            pressing: false,
            saves: Saves::new(Duration::from_secs(settings.save_s.into())),
            notes: Notes::default(),
            stats: Stats::default(),
            settings: settings.clone(),
        }
    }

    /// The thread's loop: begins, then for each language opens its pack once and serves messages until a switch or
    /// `Quit`; the old pack closes before the next opens.
    pub fn run(mut self, inbox: &Receiver<Msg>) {
        self.begin();
        loop {
            let view = self.open();
            let pack = self.parse(view.as_deref());
            self.arrive(pack.as_ref());
            if self.serve(pack.as_ref(), inbox) == Flow::Quit {
                return;
            }
        }
    }

    /// Handles messages with `seed` until one switches the language or quits, ticking after each wake.
    fn serve(&mut self, seed: Option<&Pack<'_>>, inbox: &Receiver<Msg>) -> Flow {
        loop {
            let next = match self.wait() {
                Some(wait) => inbox.recv_timeout(wait),
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            let flow = match next {
                Ok(msg) => self.handle(seed, msg),
                Err(RecvTimeoutError::Timeout) => Flow::Go,
                Err(RecvTimeoutError::Disconnected) => self.handle(seed, Msg::Quit),
            };
            if flow != Flow::Go {
                return flow;
            }
            self.tick();
        }
    }

    /// Handles one message with the open `seed`; the loop opens the new language on `Switch`.
    pub fn handle(&mut self, seed: Option<&Pack<'_>>, msg: Msg) -> Flow {
        let told = match msg {
            Msg::Typed(piece) => self.typed(seed, &piece),
            // The keyboard tells its mode again at each ask, so only a change starts a new round.
            Msg::Mode(mode) => std::mem::replace(&mut self.mode, mode) != mode,
            Msg::Lang { id, iso, name } => return self.lang(seed, id, iso, name),
            Msg::Pressed(ours) => !ours && self.clicked(seed),
            Msg::Picked(pick) => self.picked(seed, pick),
            Msg::Ask(ask) => return self.ask(seed, ask),
            Msg::PressesAsk => {
                self.presses_again();
                false
            }
            Msg::Focus(change) => self.focus(seed, change),
            Msg::Line(line) => self.heard_line(seed, line),
            Msg::Saved(emails) => self.notebook(emails),
            // The ui tells the room again at each ask, so only a change starts a new round.
            Msg::Room(extra) => std::mem::replace(&mut self.extra, extra) != extra,
            Msg::Quit => {
                self.quit();
                return Flow::Quit;
            }
        };
        if told {
            self.tell(seed);
        }
        Flow::Go
    }

    /// How long the loop waits for a message before it ticks: until the next save is due, else, or while learning is
    /// paused, no limit.
    #[must_use]
    pub fn wait(&self) -> Option<Duration> {
        let now = self.ports.clock.now();
        self.learns().then(|| self.saves.next(now)).flatten()
    }
}
