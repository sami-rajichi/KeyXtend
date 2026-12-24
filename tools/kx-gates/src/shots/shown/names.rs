//! What the files of measured views call the parts that have no UI Automation id of their own.

use super::Units;
use crate::shots::table::{Side, Spot};

/// What a file calls a thing to tick, before its number.
const TILE: &str = "tile-";
/// And a row of the menu of the tray's icon.
const ITEM: &str = "item-";
/// And what only the view knows the place of, before the name that a scene gives it.
const DRAWN: &str = "drawn-";
/// And the buttons beside the pager of Settings.
const FEET: [(&str, Side); 2] = [("foot-left", Side::Left), ("foot-right", Side::Right)];
/// And the box around the buttons of a number's row, before its id.
const BUTTONS: &str = "buttons-";
/// And the answers of the banner, and the one that turns it down.
const ALONE: [(&str, Spot); 2] = [("answers", Spot::Answers), ("later", Spot::Later)];

/// The part that a file calls `name`, as a scene names it; none for a tile or a menu's row without a number.
pub(super) fn spot(name: &str) -> Option<Spot> {
    if let Some(n) = name.strip_prefix(TILE) {
        return n.parse().ok().map(Spot::Tile);
    }
    if let Some(n) = name.strip_prefix(ITEM) {
        return n.parse().ok().map(Spot::Item);
    }
    if let Some(own) = name.strip_prefix(DRAWN) {
        return Some(Spot::Drawn(own.into()));
    }
    if let Some(row) = name.strip_prefix(BUTTONS) {
        return Some(Spot::Buttons(row.into()));
    }
    if let Some((_, spot)) = ALONE.iter().find(|(own, _)| *own == name) {
        return Some(spot.clone());
    }
    let foot = FEET.iter().find(|(foot, _)| *foot == name);
    Some(foot.map_or_else(|| Spot::Part(name.into()), |(_, side)| Spot::Foot(*side)))
}

/// What a file calls `spot`, which has no id; none for one that has or that is no single part.
pub fn name(spot: &Spot) -> Option<String> {
    let alone = |all: &[(&str, Spot)]| {
        let own = all.iter().find(|(_, of)| of == spot)?;
        Some(own.0.to_string())
    };
    match spot {
        Spot::Tile(n) => Some(format!("{TILE}{n}")),
        Spot::Item(n) => Some(format!("{ITEM}{n}")),
        Spot::Drawn(own) => Some(format!("{DRAWN}{own}")),
        Spot::Buttons(row) => Some(format!("{BUTTONS}{row}")),
        Spot::Foot(side) => {
            let foot = FEET.iter().find(|(_, of)| of == side)?;
            Some(foot.0.to_string())
        }
        _ => alone(&ALONE),
    }
}

/// The parts that `spot` names, as `part` gives each by the file's name for it: one of an id or of the names above, the
/// first or last button of a number's row, or things to tick by their number; none when one is missing or it names
/// something else.
pub(super) fn named(spot: &Spot, part: impl Fn(&str) -> Option<Units>) -> Option<Vec<Units>> {
    match spot {
        Spot::Id(id) | Spot::Part(id) => Some(vec![part(id)?]),
        Spot::Parts(ids) => ids.iter().map(|id| part(id)).collect(),
        Spot::Tiles(count) => (0..*count).map(|n| part(&name(&Spot::Tile(n))?)).collect(),
        Spot::Button(nth) => {
            let [x, y, w, h] = part(&format!("{BUTTONS}{}", nth.of))?;
            let left = if nth.n == 0 { x } else { x + w - h };
            Some(vec![[left, y, h, h]])
        }
        _ => Some(vec![part(&name(spot)?)?]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_has_no_id_is_called_the_same_both_ways() {
        for own in [
            "tile-3",
            "item-0",
            "drawn-version",
            "buttons-days",
            "answers",
            "later",
            "foot-left",
        ] {
            let spot = spot(own).expect(own);
            assert_eq!(name(&spot).as_deref(), Some(own));
        }
        assert_eq!(spot("fill.save"), Some(Spot::Part("fill.save".into())));
        assert_eq!((spot("item-a"), name(&Spot::Badge)), (None, None));
    }
}
