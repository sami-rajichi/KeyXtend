//! The marked text or the caret in the box in front as the pose has it, in place of any other program's, so the strip
//! shows only by the picture tool's own box and no key of it could ever reach another one.

use super::pose::{Pose, Poses, held, sides};
use kx_module_api::ports::{
    BASE_DPI, ChipsView, Rect, Screen, SelChip, SelConfig, SelError, SelKind, SelRun, SelSpot,
    SelectionWatch,
};
use kx_module_api::{Bus, EventError, Redacted, Subscription};
use std::sync::{Arc, Mutex};
use toml::Value;

/// What is marked in the box in front.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marked {
    /// The marked words on their one line.
    pub text: Option<Rect>,
    /// The caret after a click, with nothing marked.
    pub caret: Option<Rect>,
    /// The work area of the screen they are on, and its dots per inch.
    pub screen: Option<(Rect, u32)>,
    /// The strip shows its Copy as right after a click, without one.
    pub copied: bool,
}

/// The box in `value`.
fn rect(value: &Value) -> Option<Rect> {
    let [x, y, w, h] = sides(value)?.try_into().ok()?;
    Some(Rect { x, y, w, h })
}

/// The screen `[x, y, width, height, dpi]` in `value`.
fn screen(value: &Value) -> Option<(Rect, u32)> {
    let [x, y, w, h, dpi] = sides(value)?.try_into().ok()?;
    Some((Rect { x, y, w, h }, dpi.try_into().ok()?))
}

impl Marked {
    /// Takes `value` for `key`; none when the key is not one of these or its value does not read.
    pub fn take(&mut self, key: &str, value: &Value) -> Option<()> {
        match key {
            "marked" => self.text = Some(rect(value)?),
            "caret" => self.caret = Some(rect(value)?),
            "screen" => self.screen = Some(screen(value)?),
            "copied" => self.copied = value.as_bool()?,
            _ => return None,
        }
        Some(())
    }
}

/// What a look at the box of `pose` finds: no box at all when nothing is marked and there is no caret.
fn spot(pose: &Pose) -> SelSpot {
    let Marked {
        text,
        caret,
        screen,
        ..
    } = pose.marked;
    let none = Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    };
    let (rect, dpi) = screen.unwrap_or((none, BASE_DPI));
    SelSpot {
        box_id: pose.boxed,
        kind: if text.or(caret).is_some() {
            SelKind::Editable
        } else {
            SelKind::Closed
        },
        selected: text.is_some(),
        first: text,
        last: text,
        caret,
        screen: Screen {
            rect,
            dpi,
            primary: true,
        },
        unplaced: false,
        offset: None,
    }
}

/// Watches the posed box.
pub struct PosedStrip(pub Arc<Poses>);

/// A watch of it, with what the last pose with a box of its own showed.
struct Run(Arc<Mutex<SelSpot>>);

impl SelectionWatch for PosedStrip {
    fn watch(&self, _: SelConfig, tell: Box<dyn Fn() + Send>) -> Result<Box<dyn SelRun>, SelError> {
        let now = Arc::new(Mutex::new(spot(&self.0.now())));
        let heard = Arc::clone(&now);
        self.0.hear(Box::new(move |pose| {
            if pose.boxed == pose.number {
                *held(&heard) = spot(pose);
                tell();
            }
        }));
        Ok(Box::new(Run(now)))
    }
}

impl SelRun for Run {
    fn look(&mut self) -> Result<SelSpot, SelError> {
        Ok(*held(&self.0))
    }

    fn ours(&self) -> bool {
        false
    }

    fn still(&mut self, box_id: u64) -> bool {
        let now = held(&self.0);
        now.box_id == box_id && now.selected
    }

    fn read(&mut self, _: u64, _: u16) -> Result<Redacted<String>, SelError> {
        Err(SelError::Refused)
    }

    fn clip_holds(&self) -> bool {
        true
    }
}

/// Has the strip on `bus` show Copy as right after a click whenever a pose says so; it lasts as long as the result.
///
/// # Errors
/// When the bus refuses to be heard.
pub fn copied(poses: &Poses, bus: Bus) -> Result<Subscription, EventError> {
    let last = Arc::new(Mutex::new(ChipsView::Hidden));
    let into = Arc::clone(&last);
    let heard = bus.subscribe(move |view: &ChipsView| *held(&into) = view.clone())?;
    poses.hear(Box::new(move |pose| {
        let mut view = held(&last).clone();
        if let (true, ChipsView::Shown { acted, .. }) = (pose.marked.copied, &mut view) {
            *acted = Some(SelChip::Copy);
            if let Err(error) = bus.publish(&view) {
                tracing::warn!(%error, "the strip was not told of the made-up click");
            }
        }
    }));
    Ok(heard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::pose::tests::told;
    use kx_test_support::tempdir::TempDir;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const CONFIG: SelConfig = SelConfig {
        settle_ms: 1,
        read_ms: 1,
        looks_per_s: 1,
    };

    #[test]
    fn the_strip_finds_the_marked_words_then_the_caret_and_a_made_up_click_changes_neither() {
        let dir = TempDir::new("posed-strip").expect("a folder");
        let poses = Poses::open(told(dir.path(), "number = 1"));
        let count = Arc::new(AtomicUsize::new(0));
        let into = Arc::clone(&count);
        let tell = Box::new(move || {
            into.fetch_add(1, Ordering::Relaxed);
        });
        let watch = PosedStrip(Arc::clone(&poses));
        let mut run = watch.watch(CONFIG, tell).expect("a watch");
        assert_eq!(run.look().map(|s| s.kind), Ok(SelKind::Closed));
        let mut next = |text: &str| {
            told(dir.path(), text);
            poses.look();
            run.look().expect("a look")
        };
        let words = next("number = 2\nmarked = [10, 20, 90, 30]\nscreen = [0, 0, 1920, 1032, 120]");
        assert!(words.selected && words.kind == SelKind::Editable);
        let at = |x, y, w, h| Some(Rect { x, y, w, h });
        assert_eq!(
            (words.first, words.last, words.caret),
            (at(10, 20, 90, 30), at(10, 20, 90, 30), None)
        );
        assert_eq!((words.screen.rect.w, words.screen.dpi), (1920, 120));
        assert_eq!(
            next("number = 3\ncopied = true"),
            words,
            "it stays as it was"
        );
        let caret = next("number = 4\ncaret = [10, 20, 2, 30]");
        assert!(!caret.selected && caret.caret == at(10, 20, 2, 30));
        assert!(run.clip_holds() && !run.ours() && !run.still(4) && !run.still(2));
        assert_eq!(run.read(4, 9), Err(SelError::Refused));
        assert_eq!(count.load(Ordering::Relaxed), 2);
    }
}
