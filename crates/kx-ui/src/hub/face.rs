//! The keyboard side of the hub: the face's JSON and actions, the window guard, the window's shape, the pointer
//! and the bubble's spot. The face expects one thread, the Qt thread that also runs the relabel timer, and is
//! called with no lock held, as its actions may send notices back.

use super::{Hub, NULL, json};
use crate::geom::{Area, bubble, outward, screen_at};
use crate::guard::{self, Next};
use kx_module_api::Notice;
use kx_module_api::ports::{Corner, FaceAction, KeyId, KeyboardFace, Point, Rect, physical};
use kx_platform::ui::UiError;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;

/// What QML redraws after an action.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Redraw {
    /// Read `board_json` again.
    pub board: bool,
    /// Read `state_json` again.
    pub state: bool,
    /// The keyboard still holds the pressed key, so the hold's beat goes on.
    pub holding: bool,
}

/// Which step of a resize the pointer is at.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Resize {
    /// The resize starts.
    Begin,
    /// The pointer moved.
    At,
    /// The resize ends.
    End,
}

impl Hub {
    pub(super) fn face(&self) -> Option<Arc<dyn KeyboardFace>> {
        self.lock().face.clone()
    }

    /// The board to draw, as the face's JSON; `null` while no face is attached.
    #[must_use]
    pub fn board_json(&self) -> String {
        self.face()
            .map_or_else(|| NULL.to_owned(), |f| f.board_json())
    }

    /// The live state, as the face's JSON with an open list shown `[ui] page_rows` rows to a page; `null` while no
    /// face is attached.
    #[must_use]
    pub fn state_json(&self) -> String {
        let rows = self.lock().settings.page_rows;
        self.face()
            .map_or_else(|| NULL.to_owned(), |f| f.state_json(rows))
    }

    /// Does `action` and says what to redraw; a notice in the face's reply goes to the banner (a failed repeat also to
    /// one warning, with no key), and a new state may show a layout in another language. Call it, like every face call
    /// here, on the Qt thread only.
    pub fn act(&self, action: FaceAction) -> Redraw {
        let Some(face) = self.face() else {
            return Redraw::default();
        };
        let tick = action == FaceAction::Tick;
        match face.act(action) {
            Ok(reply) => {
                if reply.state {
                    self.follow(&*face);
                }
                if let Some(key) = reply.notice {
                    if tick {
                        tracing::warn!("a held key's repeat was not sent");
                    }
                    self.notice(Notice::plain(key));
                }
                Redraw {
                    board: reply.board,
                    state: reply.state,
                    holding: reply.holding,
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "the keyboard refused an action");
                Redraw::default()
            }
        }
    }

    /// A press on the open panel: the letters go to the panel again (ADR-0040).
    pub fn aim_panel(&self) -> Redraw {
        self.act(FaceAction::AimPanel)
    }

    /// A press on a Snip window that shows a line: the letters go to Snip's windows (ADR-0057). The countdown and the
    /// record bar never call it.
    pub fn aim_snip(&self) -> Redraw {
        self.act(FaceAction::AimSnip)
    }

    /// Key `id` goes to the open list, `[ui] page_rows` rows per page.
    pub fn panel_key(&self, id: &str) -> Redraw {
        let rows = self.lock().settings.page_rows;
        self.act(FaceAction::PanelKey {
            key: KeyId::new(id),
            rows,
        })
    }

    /// The window now sits at `rect`, physical pixels, on the screens the `Screens` port reports; its resize corner
    /// hangs `overhang` logical pixels past the plate at size 1.
    pub fn placed(&self, rect: Rect, overhang: f64) -> Redraw {
        let screens = self.ports.screens.work_areas();
        self.act(FaceAction::Placed {
            rect,
            screens,
            overhang,
        })
    }

    /// One step of a resize, following the pointer; nothing happens when the pointer cannot be read.
    pub fn resize(&self, step: Resize) -> Redraw {
        let action = match step {
            Resize::End => FaceAction::ResizeEnd,
            Resize::Begin | Resize::At => {
                let Some(Point { x, y }) = self.cursor() else {
                    return Redraw::default();
                };
                if step == Resize::Begin {
                    FaceAction::ResizeBegin { x, y }
                } else {
                    FaceAction::ResizeAt { x, y }
                }
            }
        };
        self.act(action)
    }

    /// Where the pointer is, in physical pixels; `None` when the system cannot say.
    #[must_use]
    pub fn cursor(&self) -> Option<Point> {
        self.ports
            .screens
            .cursor()
            .map_err(log("the pointer could not be read"))
            .ok()
    }

    /// Where the bubble goes on the screen that holds `at`: the bottom `corner`, sized by the theme, in physical
    /// pixels; `None` with no screen.
    #[must_use]
    pub fn bubble_at(&self, at: Point, corner: Corner) -> Option<Point> {
        let screens = self.ports.screens.work_areas();
        let screen = screen_at(at, &screens)?;
        let [d, _, inset] = self.themes.shape.extra.bubble_px.map(f64::from);
        let (d, inset) = (physical(d, screen.dpi), physical(inset, screen.dpi));
        Some(bubble(screen.rect, corner, d, inset))
    }

    /// Cuts window `title` to `boxes`, in QML units at scale `dpr`; false when it is not shown yet or was refused.
    /// Call it on the UI thread.
    pub fn shape(&self, title: &str, boxes: &[Area], dpr: f64) -> bool {
        let rects: Vec<Rect> = boxes.iter().map(|b| outward(b, dpr)).collect();
        done(
            self.ports.guard.shape(title, &rects),
            "the window could not be shaped",
        )
    }

    /// Lifts our shown windows titled `title` alone in front of our others, as a tip does when it shows; false when none
    /// shows or it was refused. Call it on the UI thread.
    pub fn lift_alone(&self, title: &str) -> bool {
        done(
            self.ports.guard.lift_alone(title),
            "the window could not be lifted",
        )
    }

    /// Guard try number `attempt` (from 1), with the window titled `top` landing in front, Snip's windows spared, so
    /// they may leave the top for a system dialog (ADR-0059), and Settings spared, as it takes the focus (ADR-0064):
    /// true to try again after `[ui] guard_delay_ms`; once done, the focus goes back to the app the user had in front,
    /// unless Settings has it, and the entry watch asked next is the run's last. Call it on the UI thread.
    pub fn guard(&self, attempt: u32, top: Option<&str>) -> bool {
        let tries = self.lock().settings.guard_tries;
        // The title the window carries, which a new language may not have reached yet (never trap the owner).
        let (mut spared, kept) = (self.snip_titles(), self.settings_title_carried());
        spared.push(kept.clone());
        let spare: Vec<&str> = spared.iter().map(String::as_str).collect();
        let result = self.ports.guard.guard_own(&spare, top);
        let next = guard::next(&result, attempt, tries);
        self.guard_tried(next == Next::Done);
        match (&result, next) {
            (_, Next::Again) => return true,
            (Ok(0), Next::Done) => tracing::warn!(tries, "no window to guard"),
            (Ok(n), Next::Done) => tracing::info!(guarded = n, "windows guarded"),
            (Err(e), Next::Done) => tracing::warn!(error = %e, "the windows could not be guarded"),
        }
        self.ports.guard.give_back(Some(&kept));
        false
    }

    /// Hands the guard's lift-back cap `[ui] lift_max` and `lift_window_s` (ADR-0064), as the hub starts and attaches.
    pub(super) fn cap_lifts(&self) {
        let (max, secs) = {
            let live = self.lock();
            (live.settings.lift_max, live.settings.lift_window_s)
        };
        let window = Duration::from_secs(u64::from(secs));
        self.ports.guard.cap_lifts(max, window);
    }
}

/// A logger for a port error that gives `false`, so the caller can go on.
fn log(what: &'static str) -> impl Fn(UiError) -> bool {
    move |e| {
        tracing::warn!(error = %e, "{what}");
        false
    }
}

/// True for a done window call; a window not shown yet gives false quietly, and a refusal warns with `what`.
pub(super) fn done(result: Result<(), UiError>, what: &'static str) -> bool {
    match result {
        Ok(()) => true,
        Err(UiError::NoWindow) => false,
        Err(e) => log(what)(e),
    }
}

impl Redraw {
    /// The redraw as JSON for QML.
    #[must_use]
    pub fn to_json(self) -> String {
        json(&self)
    }
}
