//! The hub's two text sets (ADR-0020): the keyboard's, which follow the language of the layout in front unless
//! `[ui] language` pins one, and the system's, which the tray icon and its menu speak; the banner's notices speak the
//! keyboard's.

use super::{Hub, Live, Shown, Wake, json};
use crate::i18n::keys::{SIZE, SIZE_NAME, SIZES};
use crate::{I18n, Lang, os_lang, pick};
use kx_module_api::ports::KeyboardFace;
use kx_module_api::{HostOs, Notice, keys};
use serde::Serialize;
use std::sync::Arc;

/// The keyboard's texts and the system's, both on one host, and the language of the layout the keys show.
pub(super) struct Texts {
    /// The keyboard's texts.
    keyboard: Arc<I18n>,
    /// The system's texts.
    tray: Arc<I18n>,
    /// The language of the layout the keys show, as the face last named it.
    layout: String,
}

/// What following a layout changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Followed {
    /// Nothing: the layout speaks the same language.
    Same,
    /// The keyboard's texts speak a new language.
    Texts,
    /// Only the keys show a layout in another language.
    Keys,
}

impl Texts {
    /// The texts on `host` for `[ui] language` value `setting`, a layout in language `layout` and a system in `os`.
    pub(super) fn new(setting: &str, layout: &str, os: &str, host: HostOs) -> Self {
        Self {
            keyboard: Arc::new(I18n::new(pick(setting, layout), host)),
            tray: Arc::new(I18n::new(os_lang(os), host)),
            layout: layout.to_owned(),
        }
    }

    /// The keyboard's texts.
    pub(super) fn keyboard(&self) -> &I18n {
        &self.keyboard
    }

    /// The language of the layout the keys show.
    pub(super) fn layout(&self) -> &str {
        &self.layout
    }

    /// Follows `setting` and a layout in language `layout`: the keyboard's texts change first, else maybe the keys.
    fn follow(&mut self, setting: &str, layout: &str) -> Followed {
        let keys = self.layout != layout;
        layout.clone_into(&mut self.layout);
        let lang = pick(setting, layout);
        if lang.tag != self.keyboard.lang().tag {
            self.keyboard = Arc::new(I18n::new(lang, self.keyboard.host()));
            return Followed::Texts;
        }
        if keys { Followed::Keys } else { Followed::Same }
    }
}

/// A language's tag and direction, as QML reads them.
#[derive(Serialize)]
struct Tag {
    tag: &'static str,
    rtl: bool,
}

impl From<&Lang> for Tag {
    fn from(l: &Lang) -> Self {
        Self {
            tag: l.tag,
            rtl: l.rtl,
        }
    }
}

/// The keyboard's language with its size buttons' texts, and the tray's language.
#[derive(Serialize)]
struct LangView {
    #[serde(flatten)]
    keyboard: Tag,
    sizes: Vec<SizeText>,
    tray: Tag,
}

/// A size button's id in `SIZES`, its letter and its name.
#[derive(Serialize)]
struct SizeText {
    id: &'static str,
    label: String,
    name: String,
}

impl Hub {
    /// The keyboard's texts now.
    #[must_use]
    pub fn i18n(&self) -> Arc<I18n> {
        Arc::clone(&self.lock().texts.keyboard)
    }

    /// The system's texts, which the tray icon and its menu speak.
    #[must_use]
    pub fn tray_i18n(&self) -> Arc<I18n> {
        Arc::clone(&self.lock().texts.tray)
    }

    /// Reads the system's display language again, which the tray icon's menu speaks from then on: no system changes it
    /// while the app runs, but the gate build that is filmed for the book does.
    pub fn follow_system(&self) {
        let lang = os_lang(&self.ports.look.ui_language());
        let new = {
            let texts = &mut self.lock().texts;
            let new = lang.tag != texts.tray.lang().tag;
            if new {
                texts.tray = Arc::new(I18n::new(lang, texts.tray.host()));
            }
            new
        };
        if new {
            self.wake(Wake::Texts);
        }
    }

    /// The keyboard's language, its size buttons' letters and names, and the tray's language, as JSON for QML.
    #[must_use]
    pub fn lang_json(&self) -> String {
        let (t, tray) = (self.i18n(), self.tray_i18n());
        let size = |id: &'static str| SizeText {
            id,
            label: t.name_of(SIZE, id),
            name: t.name_of(SIZE_NAME, id),
        };
        json(&LangView {
            keyboard: t.lang().into(),
            sizes: SIZES.into_iter().map(size).collect(),
            tray: tray.lang().into(),
        })
    }

    /// Size button `name`'s tip with `size`, the size it gives or the size now, in the keyboard's language.
    #[must_use]
    pub fn size_tip(&self, name: &str, size: f64) -> String {
        self.i18n().size_tip(name, size)
    }

    /// Queues `notice` for the banner, unless the same one waits or shows; a crash also has an open Settings window
    /// read the features again, as the kernel heard of it first.
    pub fn notice(&self, notice: Notice) {
        let crash = keys::CRASHED.contains(&notice.key);
        if self.lock().notices.push(notice) {
            self.wake(Wake::Notices);
        }
        if crash {
            self.settings_drained();
        }
    }

    /// Wakes a new Ui object while a notice waits or shows, so a banner made at its first notice shows them.
    pub(super) fn rewake_notices(&self) {
        if self.lock().notices.held() {
            self.wake(Wake::Notices);
        }
    }

    /// The waiting notices in the keyboard's language, a question's answers with its asker's list, read for the waiting
    /// questions alone; the banner shows them from now on.
    #[must_use]
    pub fn take_notices(&self) -> Vec<Shown> {
        let wanted = self.lock().notices.wanted();
        let picks = self.picks(&wanted);
        let mut live = self.lock();
        let Live { texts, notices, .. } = &mut *live;
        notices.take(texts.keyboard(), &picks)
    }

    /// Closes shown notice `id` by no button of its own, as OK and Esc do: one that asks answers No, unless it may be
    /// skipped, which answers nothing.
    pub fn dismiss(&self, id: u64) {
        let mut live = self.lock();
        let asked = live
            .notices
            .close(id)
            .filter(|n| n.ask.is_some_and(|a| !a.skip));
        if let Some(notice) = asked {
            self.answered(live, notice, false, None);
        }
    }

    /// The notices the banner shows, told again in the keyboard's language now, each with the picks it showed.
    #[must_use]
    pub fn shown_notices(&self) -> Vec<Shown> {
        let live = self.lock();
        live.notices.shown(&live.texts.keyboard)
    }

    /// Follows the language of the layout `face` shows; a new one wakes the UI to read the keyboard's texts again,
    /// Quick-fill hears the label names in it, and a shown selection strip, voice view or Settings window is worded again.
    /// Keys in another language that leave the texts as they are wake only the give-back's rule (ADR-0023).
    pub(super) fn follow(&self, face: &dyn KeyboardFace) {
        let layout = face.lang();
        let followed = {
            let mut live = self.lock();
            let Live {
                settings, texts, ..
            } = &mut *live;
            texts.follow(&settings.language, &layout)
        };
        match followed {
            Followed::Texts => {
                self.wake(Wake::Texts);
                self.fill_relang();
                self.sel_reword();
                self.voice_reword();
                self.settings_reword();
            }
            Followed::Keys => self.wake(Wake::Layout),
            Followed::Same => {}
        }
    }
}
