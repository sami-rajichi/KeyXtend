//! What the gate build that is filmed for the book hears of the system: apps are light or dark as its command line says,
//! and its own entry starts it at sign-in. So Settings looks as on a new PC, whatever this one is set to. What it hears of
//! other programs and what its own lists hold come from the picture tool's file of poses, and no click of it reaches the
//! clipboard, a browser or a drive.

#[cfg(all(feature = "mod-news", feature = "mod-scroll"))]
mod banner;
mod beside;
mod drawn;
mod field;
mod made;
mod now;
mod page;
mod places;
pub mod pose;
#[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
mod seeds;
mod shut;
#[cfg(feature = "mod-snip")]
mod snip;
mod strip;
mod swap;
mod system;
mod tray;
#[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
mod turn;
mod typed;
#[cfg(feature = "mod-voice")]
mod voice;

use crate::boot::{Boot, Services};
pub use drawn::Drawn;
use field::PosedBox;
use kx_module_api::ports::{Calendar, LocalTime};
use kx_ui::UiPorts;
use now::NOW_MS;
use page::PosedPage;
use places::PosedPlaces;
use pose::Poses;
pub use shut::refusing;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use strip::PosedStrip;
use system::Spoken;
pub use system::{Starts, Toned};
use tray::PosedTray;
#[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
use turn::{Asker, Lists};

/// What a copy that is filmed hears, from its services' making to its kernel's.
static FILMED: OnceLock<Heard> = OnceLock::new();

/// The poses of the copy that is filmed, and its lists.
struct Heard {
    poses: Arc<Poses>,
    /// The version that the first pose gave it.
    version: Option<String>,
    /// How far its keyboard hangs past the work area's right and lower edge, as the first pose says.
    past: [i32; 2],
    #[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
    lists: Lists,
}

/// A clock that stands still.
struct Still(LocalTime);

impl Calendar for Still {
    fn now(&self) -> LocalTime {
        self.0
    }
}

/// `services` with the box in front, what the scroll pad finds, the known addresses and the app's own lists as the poses
/// in `file` have them.
#[must_use]
pub fn posed(services: Services, file: &Path) -> Services {
    let mut services = refusing(services);
    let poses = Poses::open(file.into());
    #[cfg(feature = "mod-predict")]
    {
        services.sealed = Arc::new(known(&poses.now().emails));
    }
    services.field = Arc::new(PosedBox(Arc::clone(&poses)));
    services.scroll = Arc::new(PosedPage(Arc::clone(&poses)));
    services.selection = Arc::new(PosedStrip(Arc::clone(&poses)));
    services.places = Arc::new(PosedPlaces(Arc::clone(&poses)));
    if let Some(now) = LocalTime::at(NOW_MS, 0) {
        services.calendar = Arc::new(Still(now));
    }
    #[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
    let lists = Lists::of(poses.now().made, &services.calendar.now());
    #[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
    {
        services.shelf = Arc::new(swap::Shelf(Arc::clone(&lists.copies)));
        services.vault = Arc::new(swap::Notes(Arc::clone(&lists.notes)));
    }
    let first = poses.now();
    let heard = Heard {
        version: first.version,
        past: first.past,
        poses,
        #[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
        lists,
    };
    if FILMED.set(heard).is_err() {
        tracing::warn!("a copy is filmed twice");
    }
    services
}

/// The version that a copy that is filmed tells; none for its own.
#[must_use]
pub fn version() -> Option<String> {
    FILMED.get()?.version.clone()
}

/// `ports` with the screens as a copy drawn at `percent` of its usual size must hear of them, when given, and the system's
/// language and the tray icon's menu as the poses have them, when there are any. Snip's windows then stay in every
/// capture, and no key closes them.
#[must_use]
pub fn windows(mut ports: UiPorts, percent: Option<u32>) -> UiPorts {
    let heard = FILMED.get();
    if let Some(percent) = percent {
        ports.screens = Arc::new(Drawn {
            screens: ports.screens,
            percent,
            past: heard.map_or([0; 2], |h| h.past),
        });
    }
    if let Some(heard) = heard {
        let (look, poses) = (ports.look, Arc::clone(&heard.poses));
        ports.look = Arc::new(Spoken { look, poses });
        ports.tray = Arc::new(PosedTray::new(ports.tray, &heard.poses));
        #[cfg(feature = "mod-snip")]
        {
            ports.guard = Arc::new(snip::seen::Seen(ports.guard));
            ports.esc = Arc::new(snip::seen::Deaf);
        }
    }
    ports
}

/// Follows the poses in `boot`: the modules whose lists one changes start again on them, and the strip shows a made-up
/// click. Does nothing for a copy that has no poses.
///
/// # Errors
/// When a thread does not start or the bus refuses.
pub fn follow(boot: &mut Boot) -> Result<(), Box<dyn std::error::Error>> {
    let Some(heard) = FILMED.get() else {
        return Ok(());
    };
    boot.heard
        .push(strip::copied(&heard.poses, boot.kernel.bus())?);
    typed::follow(&heard.poses, boot.kernel.bus(), Arc::clone(&boot.hub));
    system::follow(&heard.poses, Arc::clone(&boot.hub));
    #[cfg(all(feature = "mod-news", feature = "mod-scroll"))]
    banner::follow(&heard.poses, Arc::clone(&boot.hub));
    #[cfg(feature = "mod-voice")]
    if let Some(now) = LocalTime::at(NOW_MS, 0) {
        let hub = Arc::clone(&boot.hub);
        voice::follow(
            &heard.poses,
            boot.kernel.bus().clone(),
            move || hub.page_rows(),
            now,
        )?;
    }
    #[cfg(feature = "mod-snip")]
    snip::follow(&heard.poses, boot.kernel.bus().clone());
    #[cfg(all(feature = "mod-clipboard", feature = "mod-vault"))]
    {
        let (_, none) = std::sync::mpsc::channel();
        let (asker, both) = Asker::beside(std::mem::replace(&mut boot.requests, none))?;
        boot.requests = both;
        let lists = heard.lists.clone();
        let turn = move |pose: &pose::Pose| {
            if let Some(now) = LocalTime::at(NOW_MS, 0) {
                lists.turn(pose, &now, &asker);
            }
        };
        heard.poses.hear(Box::new(turn));
    }
    heard.poses.follow()?;
    Ok(())
}

/// Learned words in memory alone, which hold nothing but `emails`, the most recent first, as if they had been typed.
#[cfg(feature = "mod-predict")]
fn known(emails: &[String]) -> kx_crypto::MemoryStore {
    use kx_mod_predict::email::Emails;
    use kx_module_api::ports::SealedStore;
    let store = kx_crypto::MemoryStore::new();
    if let Some(name) = kx_mod_predict::emails_blob().filter(|_| !emails.is_empty()) {
        let bytes = Emails::new(emails, emails.len()).to_bytes();
        if let Err(error) = store.save(&name, &bytes) {
            tracing::warn!(%error, "the made-up addresses were not kept");
        }
    }
    store
}

#[cfg(all(test, feature = "mod-predict"))]
mod tests {
    use super::*;

    #[test]
    fn made_up_addresses_are_kept_as_typed_ones_and_none_leave_the_store_empty() {
        use kx_mod_predict::email::Emails;
        use kx_module_api::ports::SealedStore;
        let name = kx_mod_predict::emails_blob().expect("a name");
        assert_eq!(known(&[]).load(&name), Ok(None));
        let two = ["lina@example.com", "club@example.org"].map(String::from);
        let bytes = known(&two).load(&name).expect("loads").expect("kept");
        let back = Emails::from_bytes(&bytes, 9).expect("reads");
        assert_eq!(back.list(), two);
    }
}
