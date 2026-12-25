//! The tray icon's menu where a pose wants it: it opens as after a click on the icon, which stays untouched in the taskbar
//! of the person at the PC, and goes with the next pose.

use super::pose::{Poses, held};
use kx_platform::ui::{OnTray, Tray, TrayEvent, TrayIcon, TrayImage, UiError};
use std::sync::{Arc, Mutex};

/// The system's tray, whose icon hears the poses too.
pub struct PosedTray {
    tray: Arc<dyn Tray>,
    poses: Arc<Poses>,
}

impl PosedTray {
    /// `tray` beside `poses`.
    pub fn new(tray: Arc<dyn Tray>, poses: &Arc<Poses>) -> Self {
        let poses = Arc::clone(poses);
        Self { tray, poses }
    }
}

impl Tray for PosedTray {
    fn icon_px(&self) -> u32 {
        self.tray.icon_px()
    }

    fn show(&self, image: &TrayImage, tip: &str, on: OnTray) -> Result<Box<dyn TrayIcon>, UiError> {
        let on = Arc::new(Mutex::new(on));
        let own = Arc::clone(&on);
        let real = Box::new(move |event| held(&own)(event));
        let icon = self.tray.show(image, tip, real)?;
        self.poses.hear(Box::new(move |pose| {
            // A menu that is open would close at a click; one that is not hears nothing of another window.
            let event = pose.beside.menu.map_or(TrayEvent::Away, TrayEvent::Click);
            held(&on)(event);
        }));
        Ok(icon)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::pose::tests::told;
    use kx_module_api::ports::Point;
    use kx_platform_fake::FakeTray;
    use kx_test_support::tempdir::TempDir;

    #[test]
    fn a_pose_opens_the_menu_at_its_point_and_the_next_one_closes_it() {
        let dir = TempDir::new("posed-tray").expect("a folder");
        let poses = Poses::open(told(dir.path(), "number = 1"));
        let real = Arc::new(FakeTray::new(16));
        let tray = PosedTray::new(real.clone(), &poses);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&heard);
        let image = TrayImage::new(1, 1, vec![0; 4]).expect("a picture");
        let icon = tray.show(&image, "a", Box::new(move |e| held(&into).push(e)));
        for text in ["number = 2\nmenu = [30, 40]", "number = 3"] {
            told(dir.path(), text);
            poses.look();
        }
        real.click(Point { x: 1, y: 2 });
        let click = |x, y| TrayEvent::Click(Point { x, y });
        assert_eq!(
            *held(&heard),
            [click(30, 40), TrayEvent::Away, click(1, 2)],
            "the icon's own clicks still count"
        );
        assert_eq!((tray.icon_px(), icon.is_ok()), (16, true));
    }
}
