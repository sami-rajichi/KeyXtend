//! Draws a box one types in with what is marked in it or its caret, a page of text without its heading, which `paint`
//! lays as any word, and a letter with its grey lines.

use super::Colours;
use super::shape::Pen;
use crate::shots::desk::{Desk, Thing};
use crate::shots::letters::Letters;
use crate::shots::table::{Kind, Spot};

/// Draws `t` in `c` when it is one of the three, its words set by `letters`.
pub fn lay(
    pen: &mut Pen,
    desk: &Desk,
    t: &Thing,
    (c, letters): (&Colours, &dyn Letters),
) -> Result<(), String> {
    if !matches!(t.kind, Kind::Field | Kind::Page | Kind::Letter) {
        return Ok(());
    }
    let u = &desk.sizes.units;
    pen.fill(t.sheet, c.sheet, 1.0);
    pen.frame(t.sheet, desk.sizes.px(u.line), c.ink, u.menu_line_share);
    let pale = c.ink.over(c.sheet, u.page.share);
    for (at, line) in &t.lines {
        pen.on.word(&letters.mask(line)?, (at.x, at.y), pale);
    }
    if t.kind == Kind::Letter {
        for bar in desk.bars(t) {
            pen.fill(bar, c.ink, u.letter.share);
        }
    }
    if t.kind == Kind::Field {
        super::marked(pen, desk, c);
    }
    let caret = desk.whole_of(&Spot::Caret);
    if let Some(caret) = caret.filter(|_| t.kind == Kind::Field) {
        pen.fill(caret, c.ink, 1.0);
    }
    Ok(())
}
