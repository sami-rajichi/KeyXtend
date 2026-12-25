//! Has the dictation bar and the Voice panel show the page of `sheets` that a pose names. The real module is off in such a
//! copy, so no click reaches one, and the microphone, the models, the keys and the services stay untouched.

mod sheets;

use super::pose::Poses;
use kx_mod_voice::VoiceSettings;
use kx_module_api::Bus;
use kx_module_api::ports::{
    BarPlace, LEVEL_FULL, LocalTime, VoiceBar, VoiceLevel, VoicePage, VoiceView,
};
pub use sheets::Words;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;
use std::{io, thread};
use toml::Value;

/// The thread that tells the made-up sound, as a debugger shows it.
const THREAD: &str = "gate-sound";
/// The made-up sound: a calm voice, always as loud.
const SOUND: VoiceLevel = VoiceLevel {
    level: LEVEL_FULL / 10 * 7,
};

/// The keys of a pose's page, all of them.
const KEYS: usize = 7;

/// The page that a pose names, in the words of its language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Voice {
    /// Its name.
    pub shows: String,
    /// What it says.
    pub words: Words,
}

/// The page that `value` tells; none when a key is missing or unknown.
pub fn read(value: &Value) -> Option<Voice> {
    let all = value.as_table().filter(|all| all.len() == KEYS)?;
    let text = |key: &str| all.get(key)?.as_str().map(str::to_owned);
    Some(Voice {
        shows: text("shows")?,
        words: Words {
            iso: text("iso")?,
            name: text("name")?,
            said: text("said")?,
            later: text("later")?,
            card: text("card")?,
            folder: text("folder")?,
        },
    })
}

/// The page that shows nothing.
const fn hidden() -> VoicePage {
    VoicePage {
        round: 0,
        bar: VoiceBar::Hidden,
        panel: None,
        place: BarPlace::Above,
        sounds: false,
        mark: None,
    }
}

/// Has each pose of `poses` show its page on `bus` at `now`, `rows` to a page of the panel and with a sound while its bar
/// listens; one without a page takes the last one away.
///
/// # Errors
/// When the thread of the sound does not start.
pub fn follow(
    poses: &Poses,
    bus: Bus,
    rows: impl Fn() -> u8 + Send + 'static,
    now: LocalTime,
) -> io::Result<()> {
    let listens = Arc::new(AtomicBool::new(false));
    sound(Arc::downgrade(&listens), bus.clone())?;
    let round = AtomicU32::new(0);
    poses.hear(Box::new(move |pose| {
        let last = round.load(Ordering::SeqCst);
        if pose.voice.is_none() && last == 0 {
            return;
        }
        let named = pose.voice.as_ref();
        let shown =
            named.and_then(|v| sheets::page(&v.shows, &v.words, rows(), now, str::to_owned));
        if named.is_some() && shown.is_none() {
            tracing::warn!("a pose names no page of the bar or the Voice panel");
        }
        let page = VoicePage {
            round: last + 1,
            ..shown.unwrap_or(hidden())
        };
        round.store(page.round, Ordering::SeqCst);
        listens.store(matches!(page.bar, VoiceBar::Listening(_)), Ordering::SeqCst);
        if let Err(error) = bus.publish(&VoiceView::new(page)) {
            tracing::warn!(%error, "the made-up page of the Voice panel was not told");
        }
    }));
    Ok(())
}

/// Tells the sound on `bus` as often as the product does while `listens`, for as long as somebody keeps that.
fn sound(listens: Weak<AtomicBool>, bus: Bus) -> io::Result<()> {
    let hz = VoiceSettings::from_defaults().map_or(1, |s| s.level_hz.max(1));
    let every = Duration::from_secs(1) / u32::from(hz);
    let tell = move || {
        while let Some(listens) = listens.upgrade() {
            if listens.load(Ordering::SeqCst) {
                let _ = bus.publish(&SOUND);
            }
            drop(listens);
            thread::sleep(every);
        }
    };
    let thread = thread::Builder::new().name(THREAD.into());
    thread.spawn(tell).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::NOW_MS;
    use crate::posed::pose::Pose;
    use crate::posed::pose::tests::told;
    use kx_test_support::host::FakeCore;
    use kx_test_support::tempdir::TempDir;
    use std::sync::mpsc::channel;

    /// What a pose says for the page `shows`.
    fn text(number: u32, shows: &str) -> String {
        format!(
            "number = {number}\n[voice]\nshows = \"{shows}\"\niso = \"en\"\nname = \"English\"\n\
             said = \"One.\"\nlater = \"Two.\"\ncard = \"A card\"\nfolder = \"D:/models\""
        )
    }

    #[test]
    fn a_pose_shows_its_page_and_the_next_one_takes_it_away() {
        let dir = TempDir::new("posed-voice").expect("a folder");
        let poses = Poses::open(told(dir.path(), "number = 1"));
        let bus = Bus::new(Arc::new(FakeCore::default()));
        let (tx, seen) = channel();
        let _heard = bus
            .subscribe(move |view: &VoiceView| {
                let _ = tx.send(Arc::clone(&view.0));
            })
            .expect("heard");
        let now = LocalTime::at(NOW_MS, 0).expect("a time");
        follow(&poses, bus, || 5, now).expect("a thread");
        let next = |text: &str| {
            told(dir.path(), text);
            poses.look();
            seen.try_recv().ok()
        };
        assert_eq!(next("number = 2"), None, "nothing shows yet");
        let home = next(&text(3, "home")).expect("a page");
        assert_eq!((home.round, &home.bar), (1, &VoiceBar::Hidden));
        assert!(home.panel.is_some());
        let typed = next(&text(4, "typed")).expect("a page");
        assert!(matches!(typed.bar, VoiceBar::Text(_)) && typed.panel.is_none());
        let gone = next("number = 5").expect("a page");
        assert_eq!(
            *gone,
            VoicePage {
                round: 3,
                ..hidden()
            }
        );
        let none = next(&text(6, "other")).expect("a page");
        assert_eq!(
            *none,
            VoicePage {
                round: 4,
                ..hidden()
            }
        );
    }

    #[test]
    fn a_page_reads_whole_or_not_at_all() {
        let voice = Pose::parse(&text(1, "home")).and_then(|p| p.voice);
        assert_eq!(
            voice.map(|v| (v.shows, v.words.iso)),
            Some(("home".into(), "en".into()))
        );
        for bad in [
            "voice = 1",
            "[voice]\nshows = \"home\"",
            "[voice]\nmore = 1",
        ] {
            assert_eq!(Pose::parse(bad), None, "{bad}");
        }
    }
}
