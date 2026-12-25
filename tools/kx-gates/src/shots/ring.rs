//! Where the hold's ring and its burst lie at a moment, worked out from the theme's own tokens around the press.

use kx_module_api::ports::{Point, Rect};
use kx_theme::Themes;

use super::area::{self, whole};
use super::moment::Speeds;

/// The burst's length in the theme's motion tokens.
const BURST: &str = "burst";
/// How often the curve's share is halved; far finer than a pixel.
const HALVINGS: usize = 32;

/// The ring's and badge's sizes in units, and how the burst grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// The ring's side.
    side: f64,
    /// The burst ring's side at its own size, and its scale from start to end.
    burst: (f64, [f64; 2]),
    /// The dots' size, their scale at the end, and how far their middles fly.
    dots: (f64, f64, [f64; 2]),
    /// The burst's curve: its two controls.
    curve: [f64; 4],
    /// How long it lasts, in ms.
    burst_ms: f64,
    /// The badge beside the pointer: right, down, width, height, while it shows its picture alone.
    badge: [f64; 4],
    /// The room before the badge's word, and the word's size.
    word: [f64; 2],
    /// How strong that word is set.
    pub weight: u16,
}

impl Ring {
    /// The sizes in `themes`, for a pointer `grow` times as large as Windows' own, which pushes the badge out.
    pub fn of(themes: &Themes, grow: f64) -> Result<Self, String> {
        let (r, b, m) = (&themes.shape.ring, &themes.shape.badge, &themes.motion.full);
        let amount = &m.ring.amount;
        let timed = m.moves.get(BURST).ok_or("the theme times no burst")?;
        let [x1, y1, x2, y2, ..] = timed.bez.map(f64::from);
        let [pad_y, pad_x] = b.pad_px.map(f64::from);
        let icon = f64::from(b.icon_px);
        let [right, down] = b.offset_px.map(|v| f64::from(v) * grow);
        Ok(Self {
            side: f64::from(r.box_px),
            burst: (f64::from(r.burst_px[0]), amount.burst_scale.map(f64::from)),
            dots: (
                f64::from(r.dot_px),
                f64::from(amount.dot_end),
                r.fly_px.map(f64::from),
            ),
            curve: [x1, y1, x2, y2],
            burst_ms: f64::from(timed.ms),
            badge: [right, down, icon + 2.0 * pad_x, icon + 2.0 * pad_y],
            word: [b.gap_px, b.font_px].map(f64::from),
            weight: b.weight,
        })
    }

    /// The app's times, with the hold's own from the mouse settings.
    pub fn speeds(&self, ring_after: f64, hold: f64) -> Speeds {
        Speeds {
            ring_after,
            hold,
            burst: self.burst_ms,
        }
    }

    /// The ring's box around the press `p` at `scale` pixels to a unit.
    pub fn whole(&self, p: Point, scale: f64) -> Rect {
        area::around(p, whole(self.side * scale))
    }

    /// The box of the burst around `p` once `share` of its time is gone.
    pub fn burst(&self, p: Point, scale: f64, share: f64) -> Rect {
        let far = self.eased(share);
        let between = |[from, to]: [f64; 2]| from + (to - from) * far;
        let ring = self.burst.0 * between(self.burst.1);
        let (dot, dot_end, fly) = self.dots;
        let dots = 2.0 * between(fly) + dot * between([1.0, dot_end]);
        area::around(p, whole(ring.max(dots) * scale))
    }

    /// The badge beside the pointer at `p`, while it shows its picture alone.
    pub fn badge(&self, p: Point, scale: f64) -> Rect {
        let [right, down, wide, high] = self.badge.map(|v| whole(v * scale));
        area::rect(p.x + right, p.y + down, wide, high)
    }

    /// The size of the badge's word at `scale` pixels to a unit, in whole pixels.
    pub fn word_px(&self, scale: f64) -> i32 {
        whole(self.word[1] * scale)
    }

    /// `badge` once it holds a word that is `word` pixels wide.
    pub fn worded(&self, p: Point, scale: f64, word: i32) -> Rect {
        let badge = self.badge(p, scale);
        let more = whole(self.word[0] * scale) + word;
        area::rect(badge.x, badge.y, badge.w + more, badge.h)
    }

    /// How far the burst's curve has come once `share` of its time is gone.
    fn eased(&self, share: f64) -> f64 {
        let [x1, y1, x2, y2] = self.curve;
        let along = |a: f64, b: f64, t: f64| {
            let u = 1.0 - t;
            3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..HALVINGS {
            let mid = f64::midpoint(lo, hi);
            if along(x1, x2, mid) < share {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        along(y1, y2, f64::midpoint(lo, hi))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Point = Point { x: 500, y: 300 };

    fn ring() -> Ring {
        grown(1.0)
    }

    /// The shipped sizes for a pointer `grow` times as large as usual.
    fn grown(grow: f64) -> Ring {
        Ring::of(&Themes::shipped().expect("themes"), grow).expect("a ring")
    }

    #[test]
    fn the_ring_is_76_units_around_the_press_and_the_badge_lower_right() {
        assert_eq!(ring().whole(P, 2.0), area::rect(424, 224, 152, 152));
        assert_eq!(ring().badge(P, 2.0), area::rect(532, 336, 54, 38));
        assert_eq!(
            grown(1.5).badge(P, 2.0),
            area::rect(548, 354, 54, 38),
            "a larger pointer pushes it out"
        );
        assert_eq!(ring().worded(P, 2.0, 60), area::rect(532, 336, 122, 38));
        assert_eq!(ring().word_px(2.0), 21);
        let s = ring().speeds(150.0, 1500.0);
        assert_eq!((s.ring_after, s.hold, s.burst), (150.0, 1500.0, 420.0));
    }

    #[test]
    fn the_burst_grows_from_its_first_size_to_its_last() {
        let r = ring();
        let side = |share| r.burst(P, 2.0, share).w;
        assert_eq!(side(0.0), 36, "the dots start 6 units out and are 6 wide");
        assert_eq!(side(1.0), 150, "60 units at 1.25");
        let third = side(1.0 / 3.0);
        assert!((60..=110).contains(&third), "a third of the time: {third}");
        assert!((0..10).all(|n| side(f64::from(n) / 10.0) <= side(f64::from(n + 1) / 10.0)));
    }

    #[test]
    fn a_curve_that_is_a_line_keeps_the_share() {
        let line = Ring {
            curve: [0.25, 0.25, 0.75, 0.75],
            ..ring()
        };
        assert!((line.eased(0.3) - 0.3).abs() < 1e-6);
    }
}
