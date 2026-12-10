//! The kinds of click QML names to `Hub::settings_act`, with the row's owner and key the view gives and an argument,
//! and what each one asks of the hub.

use crate::i18n::spelled;
use kx_module_api::page::Section;

/// Show the section whose id is the key.
pub const SECTION: &str = "section";
/// Show the section's Advanced page.
pub const ADVANCED: &str = "advanced";
/// Back from a sub-page, else from the Advanced page.
pub const BACK: &str = "back";
/// Turn a page: back when the argument is below 0, on when above.
pub const PAGE: &str = "page";
/// Open the row's sub-page.
pub const OPEN: &str = "open";
/// Step the row: minus when the argument is below 0, plus when above.
pub const STEP: &str = "step";
/// Flip the row's switch.
pub const FLIP: &str = "flip";
/// Pick the row's choice at the argument's place.
pub const PICK: &str = "pick";
/// Tick or untick the row's chip at the argument's place.
pub const TICK: &str = "tick";
/// Flip the row's flag at the argument's place.
pub const TOGGLE: &str = "toggle";
/// Press the row's button.
pub const PRESS: &str = "press";
/// Switch the feature whose module is the owner on (1) or off (0).
pub const FEATURE: &str = "feature";
/// Try again on the feature whose module is the owner.
pub const RETRY: &str = "retry";
/// Tick or untick Arrange shortcuts' tile whose id is the key.
pub const TILE: &str = "tile";
/// Drop every tick on Arrange shortcuts.
pub const CLEAR: &str = "clear";
/// Save the ticked order on Arrange shortcuts.
pub const SAVE: &str = "save";
/// Flip Keyboard parts' switch of the owner and key its row gives.
pub const PART: &str = "part";
/// Add on a list sub-page: open its Add view, else add what it ticked or typed.
pub const ADD: &str = "add";
/// Tick or untick the open app whose id is the key, on the Add view.
pub const APP: &str = "app";
/// Remove the list item that is the key.
pub const REMOVE: &str = "remove";
/// The typed line now holds the key; it is never logged.
pub const TYPE: &str = "type";
/// Pick the language whose code is the key, on Translate into.
pub const LANG: &str = "lang";

/// A change a row's click asks for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    /// Minus, or plus when `true`.
    Step(bool),
    /// The switch.
    Flip,
    /// The choice at this place.
    Pick(usize),
    /// The chip at this place.
    Tick(usize),
    /// The flag at this place.
    Toggle(usize),
    /// The button.
    Press,
}

/// What a click asks of the hub.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Act {
    /// Show this section.
    Section(Section),
    /// Show the Advanced page.
    Advanced,
    /// Go back.
    Back,
    /// Turn a page, back when `true`.
    Page(bool),
    /// Open the row's sub-page.
    Open,
    /// Change the row.
    Edit(Edit),
    /// Switch the feature on or off.
    Feature(bool),
    /// Try the feature again.
    Retry,
    /// Tick or untick a tile.
    Tile,
    /// Drop the ticks.
    Clear,
    /// Save the ticked order.
    Save,
    /// Flip a part.
    Part,
    /// Open a list's Add view, or add.
    Add,
    /// Tick or untick an open app.
    App,
    /// Remove an item.
    Remove,
    /// The typed line changed.
    Type,
    /// Pick a language.
    Lang,
}

/// A click QML should never send: an unknown kind or section, or an argument out of range.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Bad;

/// The act of a click of `kind` on key `key` with argument `arg`.
pub(super) fn act_of(kind: &str, key: &str, arg: i32) -> Result<Act, Bad> {
    let place = || usize::try_from(arg).map_err(|_| Bad);
    let way = || match arg.signum() {
        0 => Err(Bad),
        s => Ok(s > 0),
    };
    Ok(match kind {
        SECTION => Act::Section(section(key)?),
        ADVANCED => Act::Advanced,
        BACK => Act::Back,
        PAGE => Act::Page(!way()?),
        OPEN => Act::Open,
        STEP => Act::Edit(Edit::Step(way()?)),
        FLIP => Act::Edit(Edit::Flip),
        PICK => Act::Edit(Edit::Pick(place()?)),
        TICK => Act::Edit(Edit::Tick(place()?)),
        TOGGLE => Act::Edit(Edit::Toggle(place()?)),
        PRESS => Act::Edit(Edit::Press),
        FEATURE => Act::Feature(arg != 0),
        RETRY => Act::Retry,
        TILE => Act::Tile,
        CLEAR => Act::Clear,
        SAVE => Act::Save,
        PART => Act::Part,
        ADD => Act::Add,
        APP => Act::App,
        REMOVE => Act::Remove,
        TYPE => Act::Type,
        LANG => Act::Lang,
        _ => return Err(Bad),
    })
}

/// The section whose id is `id`.
fn section(id: &str) -> Result<Section, Bad> {
    let found = Section::ALL.into_iter().find(|s| spelled(*s) == id);
    found.ok_or(Bad)
}
