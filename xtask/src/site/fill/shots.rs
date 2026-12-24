//! The pictures of the app on a page: one by day and one in the evening, and where a number on it points. Each is written
//! once, after the pages, as a text where scripts run, so that the browser reads none before a page that shows it is near.

use std::fmt::Write as _;

use super::super::escape;
use super::super::shots::{Look, Shot};
use super::Writer;

/// What starts a picture's id.
const ID: &str = "shot-";
/// What the script puts before that id to find the picture's text.
const KEPT: &str = "kept-";

impl Writer<'_> {
    /// Writes the shot `name`, which `text` describes, for each lamp; the page shows one.
    pub(super) fn shot(&mut self, at: &str, name: &str, text: &str) {
        let words = escape::attribute(&self.text(at, text));
        if self.from.shots.without {
            return;
        }
        for look in Look::ALL {
            let shot = match self.taken(name, look) {
                Ok(shot) => shot,
                Err(why) => return self.faults.add(at, why),
            };
            let ([wide, high], stem) = (shot.units(), shot.stem());
            // Writing to a string cannot fail.
            let _ = write!(
                self.out,
                "<svg class=\"{}\" width=\"{wide}\" height=\"{high}\" viewBox=\"0 0 {wide} {high}\" role=\"img\" \
                 aria-label=\"{words}\"><use href=\"#{ID}{stem}\"/></svg>",
                look.key()
            );
            self.shots.insert(stem, shot);
        }
    }

    /// Writes every picture the pages show, which stay hidden here. Where scripts run, each is only a text that says how
    /// many pixels it has.
    pub(super) fn shots(&mut self) {
        if self.shots.is_empty() {
            return;
        }
        self.out.push_str("<div id=\"shots\" hidden>");
        for (stem, shot) in std::mem::take(&mut self.shots) {
            let ([wide, high], [across, down]) = (shot.units(), shot.size);
            match self
                .pictures
                .on_paper(&shot.picture(), shot.look, self.faults)
            {
                Ok(address) => {
                    let size = format!("width=\"{wide}\" height=\"{high}\"");
                    let _ = write!(
                        self.out,
                        "<noscript id=\"{KEPT}{ID}{stem}\" data-size=\"{across} {down}\"><svg><image \
                         id=\"{ID}{stem}\" {size} href=\"{address}\"/></svg></noscript>"
                    );
                }
                Err(why) => self.faults.add(shot.picture(), why),
            }
        }
        self.out.push_str("</div>");
    }

    /// The shot `name` in the language at hand.
    fn taken(&self, name: &str, look: Look) -> Result<Shot, String> {
        let lang = self.from.texts.get(self.lang).map_or("", |t| &t.lang);
        self.from.shots.find(name, lang, look).cloned()
    }

    /// Where the mark `mark` of the shot `name` lies: in hundredths of the picture, and again for the evening where it
    /// lies elsewhere.
    pub(super) fn mark(&self, name: &str, mark: &str) -> Result<String, String> {
        if self.from.shots.without {
            return Ok(String::new());
        }
        let mut places = Vec::new();
        for look in Look::ALL {
            let shot = self.taken(name, look)?;
            let place = shot.mark(mark).ok_or_else(|| {
                let lang = self.lang();
                format!(
                    "the shot {name} has no mark {mark} in {lang} by {}",
                    look.key()
                )
            })?;
            let words = place.map(|v| format!("{}", (v * 100.0).round() / 100.0));
            places.push(words.join(" "));
        }
        places.dedup();
        Ok(places.join(" "))
    }
}
