//! What a scene may name and click in a window that comes up by itself: a panel, the strip of small keys, the banner, the
//! menu of the tray's icon and the bubble.

use crate::shots::shown::{self, Host};
use crate::shots::table::Spot;
use crate::shots::window;

/// The parts of such a window on which a click changes nothing for good and reaches no other program: every other one may
/// insert, delete, save, open or fetch something.
const SAFE: [&str; 10] = [
    "clip.delete-all",
    "clip.no",
    "clip.close",
    "fill.backup",
    "fill.back",
    "fill.edit",
    "fill.new",
    "fill.kind-login",
    "fill.close",
    "sel.translate",
];
/// And those of the rows of the two lists, before their number: a tick, and with its end after it a row's page, or the choice
/// of a made-up place.
const ROWS: [(&str, &str); 2] = [("clip.row-", ""), ("fill.row-", "-open")];

/// `id` is a row's part that `ROWS` names.
fn row(id: &str) -> bool {
    ROWS.iter().any(|(start, end)| {
        let n = id.strip_prefix(start).and_then(|n| n.strip_suffix(end));
        n.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    })
}

/// Refuses an `id` that neither Settings has nor any measured view.
pub fn known(id: &str) -> Result<(), String> {
    if shown::shows(id)? {
        return Ok(());
    }
    window::known(id)
}

/// Refuses a part on which a click would act outside the test build, or change what it keeps.
pub fn stays(id: &str) -> Result<(), String> {
    if !shown::popped(id)? || SAFE.contains(&id) || row(id) {
        return window::stays(id);
    }
    Err(format!("a click on {id} is none that a picture may need"))
}

/// Refuses a row of the menu, or something else that only a measured view knows, when none shows it.
pub fn measured(spot: &Spot) -> Result<(), String> {
    match (spot, shown::name(spot)) {
        (Spot::Item(_) | Spot::Drawn(_), Some(name)) if shown::shows(&name)? => Ok(()),
        (Spot::Item(_) | Spot::Drawn(_), _) => Err("no view shows it".into()),
        _ => Ok(()),
    }
}

/// `spot` lies in such a window, so no zoom has to open Settings for it.
pub fn pops(spot: &Spot) -> Result<bool, String> {
    if let Spot::Window(title) = spot {
        return Ok(Host::POPS.iter().any(|host| host.title() == Some(title)));
    }
    let own = shown::name(spot);
    let id = own.as_ref().or_else(|| spot.parts().first());
    let first = id.map(|id| shown::popped(id)).transpose()?;
    Ok(first == Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panels_rows_and_its_way_out_may_be_clicked_and_nothing_that_acts() {
        for id in [
            "clip.row-1",
            "clip.no",
            "fill.row-0-open",
            "fill.kind-login",
            "fill.close",
            "sel.translate",
        ] {
            assert_eq!(stays(id), Ok(()), "{id}");
        }
        for id in [
            "clip.insert",
            "clip.yes",
            "clip.delete",
            "fill.row-0-user",
            "sel.copy",
            "fill.save",
        ] {
            assert!(stays(id).is_err(), "{id}");
        }
        assert!(known("clip.row-1").is_ok() && known("clip.none").is_err());
        assert_eq!(pops(&Spot::Window("window.clip".into())), Ok(true));
        assert_eq!(pops(&Spot::Window("window.settings".into())), Ok(false));
        assert_eq!(pops(&Spot::Part("fill.save".into())), Ok(true));
    }
}
