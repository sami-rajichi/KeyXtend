//! The space bar's text (ADR-0022): the OS's names lose their hidden marks, readers hear them filled into
//! `lang.space`, and the bar draws them as pieces in a row that reads the keyboard text's way, so the language always
//! reads first.

use super::I18n;
use super::keys::SPACE;
use fluent_bundle::FluentArgs;
use kx_module_api::{clean, is_arabic};
use serde::Serialize;

/// `lang.space`'s variable for the language.
const LANG_VAR: &str = "lang";
/// `lang.space`'s variable for the layout.
const LAYOUT_VAR: &str = "layout";

/// One piece of the space bar: a name or the joiner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SpacePiece {
    /// What it shows.
    pub text: String,
    /// It holds an Arabic letter, so it takes the Arabic font.
    pub ar: bool,
}

/// The space bar's pieces in reading order, and the way the keyboard's text reads, which the row follows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SpaceView {
    /// The keyboard's text reads right to left.
    pub rtl: bool,
    /// The language, the joiner and the layout; one part alone when only one is known.
    pub pieces: Vec<SpacePiece>,
}

impl I18n {
    /// The space bar's text from `parts`, the OS's names: the language, then the layout when known. Each loses its
    /// hidden marks, and a part that was only marks is left out.
    #[must_use]
    pub fn space(&self, parts: &[String]) -> String {
        let mut rest = names(parts);
        let first = rest.next().unwrap_or_default();
        rest.fold(first, |lang, layout| {
            self.format(SPACE, Some(&args(lang, layout)))
        })
    }

    /// The space bar's pieces from `parts`, cleaned as `space` cleans them: each part, with what `lang.space` holds
    /// between its variables between two parts, so they read as `space` does.
    #[must_use]
    pub fn space_view(&self, parts: &[String]) -> SpaceView {
        let joiner = self.joiner();
        let mut pieces = Vec::new();
        for name in names(parts) {
            if !pieces.is_empty() {
                pieces.push(piece(joiner.clone()));
            }
            pieces.push(piece(name));
        }
        SpaceView {
            rtl: self.lang().rtl,
            pieces,
        }
    }

    /// Exactly what `lang.space` holds between its two variables, found by filling them with their markers; empty
    /// when the layout does not follow the language.
    fn joiner(&self) -> String {
        let [lang, layout] = [LANG_VAR, LAYOUT_VAR].map(marker);
        let filled = self.format(SPACE, Some(&args(lang.clone(), layout.clone())));
        let after = filled.split_once(&lang).map_or("", |(_, rest)| rest);
        after
            .split_once(&layout)
            .map_or("", |(between, _)| between)
            .to_owned()
    }
}

/// A marker for variable `name`, written as the pattern writes it (`{$lang}`), so it is no text a translation holds.
fn marker(name: &str) -> String {
    format!("{{${name}}}")
}

/// The names of `parts` that hold more than hidden marks, without them.
fn names(parts: &[String]) -> impl Iterator<Item = String> + '_ {
    parts.iter().map(|p| clean(p)).filter(|p| !p.is_empty())
}

/// `lang.space`'s variables.
fn args(lang: String, layout: String) -> FluentArgs<'static> {
    let mut values = FluentArgs::new();
    values.set(LANG_VAR, lang);
    values.set(LAYOUT_VAR, layout);
    values
}

/// Piece `text`, in the Arabic font when it holds an Arabic letter.
fn piece(text: String) -> SpacePiece {
    SpacePiece {
        ar: is_arabic(&text),
        text,
    }
}
