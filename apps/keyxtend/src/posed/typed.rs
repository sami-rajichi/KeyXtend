//! What a pose types, made up: it goes to the line that waits for it as the keyboard's own keys send theirs, so no key
//! is clicked and nothing is typed into any program.

use super::pose::{Pose, Poses, texts};
use kx_module_api::ports::{ClipKey, FillKey, PanelKey, Piece, Typed};
use kx_module_api::{Bus, EventError, Redacted};
use kx_ui::{Hub, settings_acts};
use std::sync::Arc;
use toml::Value;

/// The lines, by the picture tool's names for them.
const LINES: [(&str, Line); 4] = [
    ("box", Line::Box),
    ("clip", Line::Clip),
    ("fill", Line::Fill),
    ("settings", Line::Settings),
];

/// A line that takes letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// The box in front, for the suggestions.
    Box,
    /// The search of the clipboard history's panel.
    Clip,
    /// The line of Quick-fill's page that waits.
    Fill,
    /// The line of Settings' page that shows.
    Settings,
}

/// The letters that `[line, letters]` tells, with their line; more of them only for Quick-fill, whose form has a line for
/// each.
pub fn read(value: &Value) -> Option<(Line, Vec<String>)> {
    let mut letters = texts(value)?.into_iter();
    let first = letters.next()?;
    let (_, line) = LINES.iter().find(|(id, _)| *id == first)?;
    let letters: Vec<String> = letters.collect();
    let fits = letters.len() == 1 || *line == Line::Fill && !letters.is_empty();
    fits.then_some((*line, letters))
}

/// Has each of `all` typed into the lines of Quick-fill's page, from the one that waits downwards.
fn form(all: &[String], bus: &Bus) -> Result<(), EventError> {
    for (n, letters) in all.iter().enumerate() {
        if n > 0 {
            bus.publish(&FillKey(PanelKey::Down))?;
        }
        bus.publish(&FillKey(PanelKey::Text(Redacted::new(letters.clone()))))?;
    }
    Ok(())
}

/// Has `all` typed into `line`.
fn send(line: Line, all: &[String], bus: &Bus, hub: &Arc<Hub>) -> Result<(), EventError> {
    let text = |s: &str| Redacted::new(s.to_owned());
    let letters = all.concat();
    match line {
        Line::Fill => form(all, bus),
        Line::Clip => bus.publish(&ClipKey(PanelKey::Text(text(&letters)))),
        // One key gives one letter, and the suggestions count them.
        Line::Box => letters.chars().try_for_each(|c| {
            let piece = Piece::Text(text(&c.to_string()));
            bus.publish(&Typed { piece })
        }),
        Line::Settings => {
            hub.settings_act(settings_acts::TYPE, "", &letters, 0);
            Ok(())
        }
    }
}

/// Has each pose of `poses` that types do so, on `bus` and in `hub`.
pub fn follow(poses: &Poses, bus: Bus, hub: Arc<Hub>) {
    poses.hear(Box::new(move |pose: &Pose| {
        let Some((line, letters)) = &pose.typed else {
            return;
        };
        if let Err(error) = send(*line, letters, &bus, &hub) {
            tracing::warn!(%error, "the made-up letters were not typed");
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_name_the_line_they_go_to() {
        let of = |text: &str| {
            let table: toml::Table = text.parse().expect("TOML");
            read(&table["typed"])
        };
        let one = |line, text: &str| Some((line, vec![text.to_owned()]));
        assert_eq!(of("typed = [\"clip\", \"fri\"]"), one(Line::Clip, "fri"));
        assert_eq!(of("typed = [\"box\", \"@@\"]"), one(Line::Box, "@@"));
        let shop = ["Shop", "none"].map(String::from).to_vec();
        assert_eq!(
            of("typed = [\"fill\", \"Shop\", \"none\"]"),
            Some((Line::Fill, shop))
        );
        for none in [
            "typed = [\"desk\", \"a\"]",
            "typed = [\"clip\"]",
            "typed = [\"fill\"]",
            "typed = [\"clip\", \"a\", \"b\"]",
        ] {
            assert_eq!(of(none), None, "{none}");
        }
    }
}
