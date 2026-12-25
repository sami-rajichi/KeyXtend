//! What the scroll pad finds as the pose has it, in place of the window the pointer came from: a page without an end that
//! nothing moves, so no program of the person at the PC is ever scrolled by the build that is filmed.

use super::pose::{Page, Poses};
use kx_module_api::ports::{
    Aim, Dir, Point, Reach, ScrollConfig, ScrollError, ScrollRun, ScrollTarget, TargetId,
};
use std::sync::Arc;

/// Finds the posed page.
pub struct PosedPage(pub Arc<Poses>);

/// A run over it.
struct Run(Arc<Poses>);

impl ScrollTarget for PosedPage {
    fn open(&self, _: ScrollConfig) -> Result<Box<dyn ScrollRun>, ScrollError> {
        Ok(Box::new(Run(Arc::clone(&self.0))))
    }
}

impl ScrollRun for Run {
    fn aim(&mut self) -> Result<Aim, ScrollError> {
        let pose = self.0.now();
        let area = match pose.page {
            Page::None => return Err(ScrollError::NoTarget),
            Page::Unseen => None,
            Page::At(area) => Some(area),
        };
        let middle = area.map(|r| Point {
            x: r.x + r.w / 2,
            y: r.y + r.h / 2,
        });
        Ok(Aim {
            at: middle.unwrap_or(Point { x: 0, y: 0 }),
            on_pointer: false,
            area,
            ours: false,
            id: TargetId::new(pose.number),
        })
    }

    fn turn(&mut self, _: &Aim, _: Dir, _: f64) -> Result<(), ScrollError> {
        Ok(())
    }

    fn reach(&mut self, _: &Aim, _: Dir) -> Reach {
        Reach::More
    }

    fn alive(&mut self, _: &Aim) -> bool {
        self.0.now().page != Page::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::pose::tests::told;
    use kx_module_api::ports::Rect;
    use kx_test_support::tempdir::TempDir;

    const CONFIG: ScrollConfig = ScrollConfig {
        check_ms: 1,
        read_ms: 1,
        edge_px: 1,
    };

    #[test]
    fn the_pad_finds_the_page_of_the_pose_and_goes_on_without_an_end() {
        let dir = TempDir::new("posed-page").expect("a folder");
        let poses = Poses::open(told(dir.path(), "number = 1"));
        let mut run = PosedPage(Arc::clone(&poses)).open(CONFIG).expect("a run");
        assert_eq!(run.aim(), Err(ScrollError::NoTarget));
        told(dir.path(), "number = 2\npage = []");
        poses.look();
        assert_eq!(run.aim().map(|a| (a.area, a.ours)), Ok((None, false)));
        told(dir.path(), "number = 3\npage = [10, 20, 300, 200]");
        poses.look();
        let aim = run.aim().expect("a page");
        let (x, y, w, h) = (10, 20, 300, 200);
        assert_eq!(aim.area, Some(Rect { x, y, w, h }));
        assert_eq!((aim.at, aim.id.get()), (Point { x: 160, y: 120 }, 3));
        assert_eq!(run.turn(&aim, Dir::Down, 3.0), Ok(()));
        assert_eq!(run.reach(&aim, Dir::Down), Reach::More);
        assert!(run.alive(&aim));
        told(dir.path(), "number = 4");
        poses.look();
        assert!(!run.alive(&aim), "the page is gone");
    }
}
