//! What a scene must hold that shows a page of Dictation or of Snip: the real module is off in its zoom, so no microphone,
//! model, service, screen, file or clipboard is behind that page.

use super::need;
use crate::shots::table::{Crop, Say, Scene, Step, Zoom};

/// The setting of a zoom that lists the modules it keeps off, by section and key, and the two modules' names there.
const OFF: [&str; 2] = ["kernel", "disabled"];
const DICTATION: &str = "voice";
const SNIP: &str = "snip";

/// `module` is off in `zoom`.
fn off(zoom: &Zoom, module: &str) -> bool {
    let [section, key] = OFF;
    let off = zoom.own.get(section).and_then(|s| s.get(key)?.as_array());
    off.is_some_and(|all| all.iter().any(|name| name.as_str() == Some(module)))
}

impl Scene {
    /// One of its tellings is as `is` says.
    fn tells(&self, is: impl Fn(&Say) -> bool) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|s| matches!(s, Step::Tell(say) if is(say)))
    }

    /// It has the test build show the dictation bar or the Voice panel.
    pub fn dictates(&self) -> bool {
        self.tells(|say| matches!(say, Say::Voice(_)))
    }

    /// Refuses a page of either module where that module runs, and what `snapped` refuses.
    pub(super) fn mute(&self, zoom: &Zoom) -> Result<(), String> {
        need(!self.dictates() || off(zoom, DICTATION), || {
            format!("zoom {} does not keep Dictation off", zoom.name)
        })?;
        let snaps = self.tells(|say| matches!(say, Say::Snip(_)));
        need(snaps == self.snap.is_some(), || {
            "only a scene that shows Snip's windows takes a part, and each of them does".into()
        })?;
        need(!snaps || off(zoom, SNIP), || {
            format!("zoom {} does not keep Snip off", zoom.name)
        })?;
        self.snapped()
    }

    /// Refuses a part that Snip takes past the scene's box, a cover over nothing, and any click or key while the frozen
    /// ground may lie under the pointer.
    fn snapped(&self) -> Result<(), String> {
        let Some(snap) = &self.snap else {
            return Ok(());
        };
        let inside = matches!(&self.area, Crop::Page(p) if snap.fits(p.size));
        need(inside, || {
            "what Snip takes lies past the scene's box, or that box has no size".into()
        })?;
        let marks = self.desk.iter().any(|p| p.marked.is_some());
        need(snap.cover.is_none() || marks, || {
            "a cover hides what the desk marks, and nothing is marked".into()
        })?;
        let acts = |s: &Step| {
            matches!(
                s,
                Step::Key(_) | Step::Click(_) | Step::Again(_) | Step::Press
            )
        };
        need(!self.steps.iter().any(acts), || {
            "nothing is clicked while Snip's windows show".into()
        })
    }
}
