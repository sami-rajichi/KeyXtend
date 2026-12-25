//! Has Snip's windows show the page of `sheets` that a pose names, over the picture of the made-up ground that lies beside
//! the poses. The real module is off in such a copy, so no click reaches one, and the screens, the microphone, the sound,
//! the clipboard and the files stay untouched.

pub mod seen;
mod sheets;

use super::pose::{Pose, Poses, sides};
use kx_module_api::Bus;
use kx_module_api::ports::{Rect, Shot, SnipPage, SnipView};
use sheets::Under;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use toml::Value;

/// The page that a pose names, and what lies under it, but for the ground's picture.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snip {
    /// Its name.
    pub shows: String,
    /// The file with the picture of the made-up ground, in the folder of the poses.
    pub picture: String,
    /// The ground's box and scale.
    pub screen: Rect,
    pub dpi: u32,
    /// The part that is taken.
    pub part: Rect,
    /// Where the editor opens.
    pub editor: Option<Rect>,
    /// What its cover hides.
    pub cover: Option<Rect>,
}

/// The box that `value` tells.
fn boxed(value: &Value) -> Option<Rect> {
    let [x, y, w, h] = sides(value)?.try_into().ok()?;
    Some(Rect { x, y, w, h })
}

/// The page that `value` tells, a box as its left, top, width and height; none when it holds anything else.
pub fn read(value: &Value) -> Option<Snip> {
    let mut snip = Snip::default();
    for (key, value) in value.as_table()? {
        match key.as_str() {
            "shows" => value.as_str()?.clone_into(&mut snip.shows),
            "picture" => value.as_str()?.clone_into(&mut snip.picture),
            "screen" => snip.screen = boxed(value)?,
            "dpi" => snip.dpi = value.as_integer()?.try_into().ok()?,
            "part" => snip.part = boxed(value)?,
            "editor" => snip.editor = Some(boxed(value)?),
            "cover" => snip.cover = Some(boxed(value)?),
            _ => return None,
        }
    }
    (!snip.shows.is_empty()).then_some(snip)
}

impl Snip {
    /// Its page over the picture in the folder `beside`.
    fn page(&self, beside: &Path) -> Option<SnipPage> {
        let at = self.screen;
        let (wide, high) = (u32::try_from(at.w).ok()?, u32::try_from(at.h).ok()?);
        let bytes = fs::read(beside.join(&self.picture)).ok()?;
        let under = Under {
            screen: at,
            dpi: self.dpi,
            part: self.part,
            editor: self.editor,
            cover: self.cover,
            shot: Shot::new(wide, high, bytes)?,
        };
        sheets::page(&self.shows, &under, str::to_owned)
    }
}

/// Has each pose of `poses` show its page on `bus`; one without a page takes the last one away.
pub fn follow(poses: &Poses, bus: Bus) {
    let (round, beside) = (AtomicU32::new(0), poses.folder());
    poses.hear(Box::new(move |pose: &Pose| {
        let last = round.load(Ordering::SeqCst);
        if pose.snip.is_none() && last == 0 {
            return;
        }
        let shown = pose.snip.as_ref().and_then(|s| s.page(&beside));
        if pose.snip.is_some() && shown.is_none() {
            tracing::warn!("a pose names no page of Snip, or its ground cannot be read");
        }
        let page = SnipPage {
            round: last + 1,
            ..shown.unwrap_or_else(sheets::none)
        };
        round.store(page.round, Ordering::SeqCst);
        if let Err(error) = bus.publish(&SnipView::new(page)) {
            tracing::warn!(%error, "the made-up page of Snip was not told");
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::pose::tests::told;
    use kx_module_api::ports::{BGRX_BYTES, SnipStage};
    use kx_test_support::host::FakeCore;
    use kx_test_support::tempdir::TempDir;
    use std::sync::Arc;
    use std::sync::mpsc::channel;

    /// The ground's file, and its size.
    const PICTURE: &str = "ground.raw";
    const SIZE: [usize; 2] = [40, 30];

    /// What a pose says for the page `shows`.
    fn text(number: u32, shows: &str) -> String {
        let [w, h] = SIZE;
        format!(
            "number = {number}\n[snip]\nshows = \"{shows}\"\npicture = \"{PICTURE}\"\ndpi = 96\n\
             screen = [100, 50, {w}, {h}]\npart = [110, 60, 8, 6]"
        )
    }

    #[test]
    fn a_pose_shows_its_page_over_the_ground_beside_it_and_the_next_one_takes_it_away() {
        let dir = TempDir::new("posed-snip").expect("a folder");
        let poses = Poses::open(told(dir.path(), "number = 1"));
        let bus = Bus::new(Arc::new(FakeCore::default()));
        let (tx, seen) = channel();
        let _heard = bus
            .subscribe(move |view: &SnipView| {
                let _ = tx.send(Arc::clone(&view.0));
            })
            .expect("heard");
        follow(&poses, bus);
        let next = |text: &str| {
            told(dir.path(), text);
            poses.look();
            seen.try_recv().ok()
        };
        assert_eq!(next("number = 2"), None, "nothing shows yet");
        let bare = next(&text(3, "strip")).expect("a page");
        assert_eq!(
            *bare,
            SnipPage {
                round: 1,
                ..sheets::none()
            },
            "no ground lies there"
        );
        let ground = vec![7; SIZE.iter().product::<usize>() * BGRX_BYTES];
        fs::write(dir.path().join(PICTURE), ground).expect("written");
        let strip = next(&text(4, "strip")).expect("a page");
        assert!(matches!(strip.stage, SnipStage::Strip(_)) && strip.round == 2);
        assert_eq!(strip.frozen.len(), 1);
        let gone = next("number = 5").expect("a page");
        assert_eq!(
            *gone,
            SnipPage {
                round: 3,
                ..sheets::none()
            }
        );
    }
}
