//! How the simulated hand moves: it starts and ends slowly, and presses only on our own windows.

use kx_module_api::ports::Point;
use kx_platform_windows::window;
use spike_core::pt::Pt;
use windows::Win32::Foundation::POINT;

use crate::shots::area::whole;
use crate::shots::table::Times;
use crate::simin::{self, Act};
use crate::win::{self, sleep_ms};

/// `p` as the simulated input takes it.
pub fn pt(p: Point) -> Pt {
    Pt { x: p.x, y: p.y }
}

/// `steps` points from just after `from` to exactly `to`, close together at both ends and wide in the middle.
fn way(from: Point, to: Point, steps: u32) -> Vec<Point> {
    let n = steps.max(1);
    let at = |i: u32| {
        let t = f64::from(i) / f64::from(n);
        let share = t * t * (3.0 - 2.0 * t);
        let between = |a: i32, b: i32| a + whole(f64::from(b - a) * share);
        Point {
            x: between(from.x, to.x),
            y: between(from.y, to.y),
        }
    };
    (1..=n).map(at).collect()
}

/// The points the pointer goes through from `from` to `to`, one each `step_ms` of the table; none when it is there.
pub fn along(t: &Times, from: Point, to: Point) -> Vec<Point> {
    if from == to {
        return Vec::new();
    }
    let steps = u32::try_from(t.go_ms / t.step_ms.max(1)).unwrap_or(1);
    way(from, to, steps)
}

/// Moves the pointer from `from` to `to` in the table's time.
pub fn go_to(t: &Times, from: Point, to: Point) -> Result<(), String> {
    for at in along(t, from, to) {
        simin::as_user(&[Act::Move(pt(at))])?;
        sleep_ms(t.step_ms);
    }
    Ok(())
}

/// The simulated hand's left button: where it went down, until it is known to be up again.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Button(Option<Point>);

impl Button {
    /// It went down at `at`.
    pub fn down(&mut self, at: Point) {
        self.0 = Some(at);
    }

    /// It may still be down.
    pub fn held(&self) -> bool {
        self.0.is_some()
    }

    /// Lets it go with `send` where the pointer is, `here`, else where it went down; it counts as down until `send` says
    /// that it went out.
    pub fn up(
        &mut self,
        here: Option<Point>,
        send: impl FnOnce(Point) -> Result<(), String>,
    ) -> Result<(), String> {
        let Some(at) = self.0 else { return Ok(()) };
        send(here.unwrap_or(at))?;
        self.0 = None;
        Ok(())
    }
}

/// Fails, naming the window, when the one on top at `at` belongs to none of the processes `pids`.
pub fn ours(at: Point, pids: &[u32]) -> Result<(), String> {
    let top = win::root_at(POINT { x: at.x, y: at.y });
    if pids.contains(&win::owner(top).0) {
        Ok(())
    } else {
        Err(format!(
            "{} lies where the click would go, so nothing was clicked",
            win::describe(top)
        ))
    }
}

/// Fails, naming the window, when the one in front belongs to none of the processes `pids`.
pub fn front(pids: &[u32]) -> Result<(), String> {
    let front = window::foreground();
    if pids.contains(&win::owner(front).0) {
        Ok(())
    } else {
        Err(format!(
            "{} is in front and would take what the key types, so nothing was clicked",
            win::describe(front)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_counts_as_down_until_its_release_went_out() {
        let (at, now) = (Point { x: 1, y: 2 }, Point { x: 3, y: 4 });
        let mut b = Button::default();
        let never = |_| -> Result<(), String> { panic!("nothing was down") };
        assert_eq!(b.up(Some(now), never), Ok(()));
        b.down(at);
        assert_eq!(
            b.up(Some(now), |_| Err("refused".into())),
            Err("refused".into())
        );
        assert!(b.held(), "the end tries again");
        let mut sent = Vec::new();
        let hidden = b.up(None, |p| {
            sent.push(p);
            Ok(())
        });
        assert_eq!(
            (hidden, sent, b.held()),
            (Ok(()), vec![at], false),
            "a hidden pointer"
        );
        b.down(at);
        let there = b.up(Some(now), |p| {
            (p == now).then_some(()).ok_or("elsewhere".into())
        });
        assert_eq!(there, Ok(()));
    }

    #[test]
    fn a_way_ends_exactly_at_its_goal_and_starts_and_ends_slowly() {
        let (from, to) = (Point { x: 10, y: 500 }, Point { x: 1010, y: 0 });
        let all = way(from, to, 50);
        assert_eq!((all.len(), all[49]), (50, to));
        assert_eq!(
            all[24],
            Point { x: 510, y: 250 },
            "half of it in half the time"
        );
        let step = |n: usize| all[n].x - all[n - 1].x;
        assert!(step(1) < step(25) / 4 && step(49) < step(25) / 4);
        assert!(
            all.windows(2).all(|p| p[0].x <= p[1].x && p[0].y >= p[1].y),
            "it never turns back"
        );
        assert_eq!(way(from, to, 0), [to]);
    }
}
