//! The Settings window's Look section, where G8's churn and `g8 lang` pick themes: the board's Settings key
//! opens it, the rail goes to Look, each card of a route is picked by UI Automation, and Close shuts it. A route that
//! breaks off picks the owner's card again before Close, and every route ends by reading the running copy's theme.
#![cfg(windows)]

use kx_theme::Themes;

mod win;

pub use win::Route;

/// What a route that may have moved the theme says, for its error.
pub const THEME_LEFT: &str = "the theme may differ now: pick yours in Settings' Look section";
/// What a route's error adds when the owner's theme is back after all.
pub const BACK: &str = "the owner's theme is back";

/// The shipped themes' ids, in their cards' order.
pub fn themes() -> Result<Vec<String>, String> {
    let themes = Themes::shipped().map_err(|e| format!("the shipped themes: {e}"))?;
    Ok(themes.list.iter().map(|t| t.look.id.clone()).collect())
}

/// The cards a full theme cycle picks: each of `themes` once, from the one after `owner`'s, so it ends on `owner`'s.
pub fn cycle(themes: &[String], owner: &str) -> Result<Vec<String>, String> {
    let at = themes.iter().position(|t| t == owner);
    let at = at.ok_or_else(|| format!("the owner's theme {owner} is no shipped theme"))?;
    let (to, from) = themes.split_at(at + 1);
    Ok(from.iter().chain(to).cloned().collect())
}

/// One look change and back: the theme after `owner`'s, then `owner`'s; refused when only one theme ships.
pub fn change(themes: &[String], owner: &str) -> Result<Vec<String>, String> {
    match cycle(themes, owner)?.as_slice() {
        [next, .., back] => Ok(vec![next.clone(), back.clone()]),
        _ => Err(format!(
            "{owner} is the only theme, so the look cannot change"
        )),
    }
}

/// Nothing when a route that started on theme `was` ended on it, `now`; else why the run stops.
pub fn back_to(was: &str, now: &str) -> Result<(), String> {
    if was == now {
        Ok(())
    } else {
        Err(format!(
            "a theme route from {was} ended on {now}, so {THEME_LEFT}"
        ))
    }
}

/// The Settings window a route works through: UI Automation on Windows, a fake in tests.
pub trait Look {
    /// An open Settings window.
    type Win: Copy;
    /// Opens Settings with the keyboard's key and waits for its window.
    fn open(&self) -> Result<Self::Win, String>;
    /// Closes a Settings window that showed too late for `open`, if one did.
    fn close_late(&self);
    /// Goes to the Look section of `w` and waits for theme `first`'s card.
    fn section(&self, w: Self::Win, first: &str) -> Result<(), String>;
    /// Picks theme `card`'s card in `w`, unless the mouse guard stopped the gate, then rests.
    fn pick(&self, w: Self::Win, card: &str) -> Result<(), String>;
    /// Picks it also after the mouse guard's stop, as a put-back does, then rests.
    fn restore(&self, w: Self::Win, card: &str) -> Result<(), String>;
    /// Closes `w`, also after the mouse guard's stop, and waits for it to go.
    fn close(&self, w: Self::Win) -> Result<(), String>;
    /// The running copy's theme.
    fn theme(&self) -> Result<String, String>;
}

/// Where a route's picks broke off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broke {
    /// The Look section showed no cards: nothing was picked.
    Cards,
    /// The step run once the cards showed failed: nothing was picked.
    Opened,
    /// A pick failed: it, or one before it, may have moved the theme.
    Pick,
}

/// The card a route picks again before Close after its picks broke off at `broke`: the owner's once a pick was tried.
pub fn undo(broke: Broke, owner: &str) -> Option<&str> {
    (broke == Broke::Pick).then_some(owner)
}

/// How a route ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    /// Each failed step in order, then whether the owner's theme is back; none when all went and it is.
    pub error: Option<String>,
    /// The running copy was on the owner's theme after Close.
    pub theme_back: bool,
}

impl Picked {
    /// The route as one result.
    pub fn result(self) -> Result<(), String> {
        self.error.map_or(Ok(()), Err)
    }
}

/// How a route for `owner` ended, from its steps' `errors` and the running copy's `theme` after them.
fn ended(owner: &str, theme: Result<String, String>, errors: &[String]) -> Picked {
    let theme_back = theme.as_deref() == Ok(owner);
    let note = match theme {
        Ok(now) => back_to(owner, &now).err(),
        Err(e) => Some(format!("{e}; {THEME_LEFT}")),
    };
    let error = match (errors.is_empty(), note) {
        (true, note) => note,
        (false, None) => Some(format!("{}; {BACK}", errors.join("; "))),
        (false, Some(n)) => Some(format!("{}; {n}", errors.join("; "))),
    };
    Picked { error, theme_back }
}

/// Goes to Look in `w`, runs `opened` once its cards show, then picks each of `cards`; where it broke off, and why.
fn picks<L: Look>(
    l: &L,
    w: L::Win,
    cards: &[String],
    opened: &mut dyn FnMut() -> Result<(), String>,
) -> Result<(), (Broke, String)> {
    let first = cards
        .first()
        .ok_or((Broke::Cards, "no theme card to pick".to_string()))?;
    l.section(w, first).map_err(|e| (Broke::Cards, e))?;
    opened().map_err(|e| (Broke::Opened, e))?;
    let n = cards.len();
    for (i, card) in cards.iter().enumerate() {
        let left = |e| (Broke::Pick, format!("{e}; picked {i} of {n} theme cards"));
        l.pick(w, card).map_err(left)?;
    }
    Ok(())
}

/// Opens Settings through `l`, runs `opened` once Look shows its cards, picks `cards`, picks `owner`'s again when the
/// picks broke off, closes it and runs `back`, which brings the run's own window to the front; then reads the theme.
pub fn route<L: Look>(
    l: &L,
    cards: &[String],
    owner: &str,
    opened: &mut dyn FnMut() -> Result<(), String>,
    back: &dyn Fn() -> Result<(), String>,
) -> Picked {
    let mut errors = Vec::new();
    match l.open() {
        Ok(w) => {
            if let Err((broke, e)) = picks(l, w, cards, opened) {
                errors.push(e);
                let again = undo(broke, owner).map(|card| l.restore(w, card));
                errors.extend(again.and_then(Result::err));
            }
            errors.extend(l.close(w).err());
        }
        Err(e) => {
            l.close_late();
            errors.push(e);
        }
    }
    errors.extend(back().err());
    ended(owner, l.theme(), &errors)
}

#[cfg(test)]
mod tests;
