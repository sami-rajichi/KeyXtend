//! Scrolling other apps on macOS (P15, ADR-0091): a wheel event placed at the target, which takes the pointer there,
//! then the pointer's move back, posted under the permission typing already needs. The run is `kx_platform_unix`'s;
//! `desk` gives it the windows and `path` the last place the pointer was at over another app.

#[cfg(target_os = "macos")]
mod desk;
#[cfg(target_os = "macos")]
pub(crate) mod path;

#[cfg(target_os = "macos")]
pub use desk::MacScroll;

use kx_module_api::ports::Dir;
use kx_platform_unix::scroll::Wheel;
use serde::Deserialize;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("scroll.toml");

/// The shipped table; a test proves it reads, and one that does not leaves scrolling refused.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The scroll table (`scroll.toml`).
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    wheel: Wheel,
    turn: Turn,
}

/// What one turn does, and where.
#[derive(Copy, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    points: i32,
    top_layer: i64,
}

impl Turn {
    /// `turns` towards `dir`, down the page and across it, as the wheel's two axes count: up and left are above zero.
    fn axes(self, dir: Dir, turns: u32) -> [i32; 2] {
        let far = i32::try_from(turns)
            .unwrap_or(i32::MAX)
            .saturating_mul(self.points);
        match dir {
            Dir::Up => [far, 0],
            Dir::Down => [-far, 0],
            Dir::Left => [0, far],
            Dir::Right => [0, -far],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_turns_by_small_steps_each_way() {
        let t = TABLE.as_ref().expect("the shipped scroll table reads");
        assert!(t.wheel.lines > 0.0 && t.wheel.most > 0 && t.turn.points > 0);
        let p = t.turn.points;
        let two = Dir::ALL.map(|d| t.turn.axes(d, 2));
        assert_eq!(two, [[2 * p, 0], [-2 * p, 0], [0, 2 * p], [0, -2 * p]]);
        assert_eq!(t.turn.axes(Dir::Up, u32::MAX), [i32::MAX, 0]);
    }
}
