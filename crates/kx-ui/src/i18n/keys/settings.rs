//! The Settings window's translation keys (P13): a row's name is `set-` then its section and key with hyphens, its hint
//! and note that with `.hint` and `.aside`, a choice's or a flag's name that with `.` and its id, and a card's line
//! that with `-line`. The section names, controls, notes and units are groups keyed by id.

/// What every row's message starts with, before its section's name.
pub const SET_ROW: &str = "set-";
/// What joins a row's section and key in its message, and stands for an underscore of the key.
pub const SET_JOIN: &str = "-";
/// A row's hint: its message, then this.
pub const SET_HINT: &str = ".hint";
/// The note under a row, as under Light or dark: its message, then this.
pub const SET_ASIDE: &str = ".aside";
/// The line under a card's name: its row's message, `.`, the card's id, then this.
pub const SET_LINE: &str = "-line";
/// A section's name: this, then its id.
pub const SET_SECTION: &str = "set-section";
/// What a choice's or a flag's id follows in its row's message.
pub const SET_ID: &str = ".";
/// The units' group, whose names `Unit::shown` gives: each unit's text takes `$count` and `$form` as a count's.
pub const SET_UNIT: &str = "set-unit";
/// A range: `$low`, then `$high`.
pub const SET_RANGE: &str = "set-unit.range";
/// The Advanced button.
pub const SET_ADVANCED: &str = "set-control.advanced";
/// Back, from an Advanced page or a sub-page.
pub const SET_BACK: &str = "set-control.back";
/// A switch that is on.
pub const SET_ON: &str = "set-control.on";
/// A switch that is off.
pub const SET_OFF: &str = "set-control.off";
/// A value no choice matches, which is kept.
pub const SET_CUSTOM: &str = "set-control.custom";
/// A number's 0 that means never.
pub const SET_NEVER: &str = "set-control.never";
/// A stepper's minus for readers: `$row`.
pub const SET_MINUS: &str = "set-control.minus";
/// A stepper's plus for readers: `$row`.
pub const SET_PLUS: &str = "set-control.plus";
/// A choice's left chevron for readers: `$row`.
pub const SET_PREVIOUS: &str = "set-control.previous";
/// A choice's right chevron for readers: `$row`.
pub const SET_NEXT: &str = "set-control.next";
/// Arrange's Save order with its ticks: `$count`.
pub const SET_SAVE_ORDER: &str = "set-control.save-order";
/// Arrange's Clear.
pub const SET_CLEAR: &str = "set-control.clear";
/// A list's Add.
pub const SET_ADD: &str = "set-control.add";
/// The open apps' Add with its ticks: `$count`.
pub const SET_ADD_N: &str = "set-control.add-n";
/// A list row's Remove.
pub const SET_REMOVE: &str = "set-control.remove";
/// A list row's Remove for readers: `$name`, the item.
pub const SET_REMOVE_ITEM: &str = "set-control.remove-item";
/// The typed line's Cancel.
pub const SET_CANCEL: &str = "set-control.cancel";
/// The apps list's line over its rows.
pub const SET_APPS_LINE: &str = "set-lists.apps-line";
/// The apps list while it is empty.
pub const SET_APPS_NONE: &str = "set-lists.apps-none";
/// The Add view's name, the apps open now.
pub const SET_APPS_OPEN: &str = "set-lists.apps-open";
/// The Add view's line over its rows.
pub const SET_APPS_PICK: &str = "set-lists.apps-pick";
/// An open app the list holds already.
pub const SET_APPS_ADDED: &str = "set-lists.apps-added";
/// The Add view when no other app is open.
pub const SET_APPS_CLOSED: &str = "set-lists.apps-closed";
/// The endings' count note: `$count` and `$form` as a count's, then `$most`.
pub const SET_ENDINGS: &str = "set-lists.endings";
/// The variable of the endings' limit.
pub const SET_MOST_VAR: &str = "most";
/// The typed line's name, a new ending.
pub const SET_ENDING_NEW: &str = "set-lists.ending-new";
/// The mark before the typed line's field.
pub const SET_ENDING_AT: &str = "set-lists.ending-at";
/// The typed line's hint.
pub const SET_ENDING_TYPE: &str = "set-lists.ending-type";
/// The typed line's check when the ending can be added.
pub const SET_ENDING_OK: &str = "set-lists.ending-ok";
/// The tag on a Translate into row whose language is one of the keyboard's.
pub const SET_YOURS: &str = "set-lists.yours";
/// Features on or off: a feature's hint by its module's id.
pub const SET_FEATURE: &str = "set-feature";
/// The footer's note that changes apply at once.
pub const SET_APPLIES: &str = "set-note.applies";
/// A newer section's note: its rows show read-only.
pub const SET_NEWER: &str = "set-note.newer";
/// The footer's note a key brings up: Settings works by clicking only.
pub const SET_CLICK_ONLY: &str = "set-note.click-only";
/// A refused value's note on its row.
pub const SET_REFUSED: &str = "set-note.refused";
/// A minus dimmed by the tied row: `$row`.
pub const SET_ABOVE: &str = "set-note.above";
/// A plus dimmed by the tied row: `$row`.
pub const SET_BELOW: &str = "set-note.below";
/// The start at sign-in turned off in the system's own page, naming where to turn it on again, in each system's words.
pub const SET_SIGN_IN_OFF: &str = "set-note.sign-in-off";
/// The start at sign-in the system would not tell or change.
pub const SET_SIGN_IN_REFUSED: &str = "set-note.sign-in-refused";
/// A row not live, naming the switch that turns it on: `$row`.
pub const SET_UNDER: &str = "set-note.under";
/// An item the list holds already.
pub const SET_LISTED: &str = "set-note.listed";
/// An email ending that does not look like one.
pub const SET_INVALID_ENDING: &str = "set-note.invalid-ending";
/// A full list: `$count`, its limit.
pub const SET_FULL: &str = "set-note.full";
/// Picks Add (n) left out while it added others: `$count`, and `$name`, the first.
pub const SET_LEFT_OUT: &str = "set-note.left-out";
/// Picks refused before the list was full: `$picks`, their note, then `$full`, the limit's.
pub const SET_LEFT_FULL: &str = "set-note.left-full";
/// The variable of the refused picks' note.
pub const SET_PICKS_VAR: &str = "picks";
/// The variable of the full list's note.
pub const SET_FULL_VAR: &str = "full";
/// A feature a run that saves nothing keeps off.
pub const SET_KEPT_OFF: &str = "set-note.kept-off";
/// A feature whose start failed.
pub const SET_FAILED: &str = "set-note.failed";
/// A feature that can never start.
pub const SET_BLOCKED: &str = "set-note.blocked";
/// A feature that waits for another: `$module`.
pub const SET_WAITS: &str = "set-note.waits";
/// A feature that waits for one the user switched off, `$module`, which it says to switch on.
pub const SET_WAITS_OFF: &str = "set-note.waits-off";
/// A feature's switch the app refused.
pub const SET_SWITCH_REFUSED: &str = "set-note.switch-refused";
/// A feature whose Try again the app has not answered yet: `$module`, the one starting.
pub const SET_STARTING: &str = "set-note.starting";
/// Look now's row while the look it asked for runs.
pub const SET_LOOKING: &str = "set-note.looking";
/// A row whose folder did not open: `$folder`, its last two names.
pub const SET_FOLDER: &str = "set-note.folder";
/// The variable of that folder.
pub const SET_FOLDER_VAR: &str = "folder";
/// The word before a switch's shortcut example, as "Example:".
pub const SET_CHORD_LEAD: &str = "set-chord.lead";
/// What joins the example's keys for readers, as " + ".
pub const SET_CHORD_JOIN: &str = "set-chord.join";
/// What readers hear of the example: `$lead`, then `$keys`.
pub const SET_CHORD_SAID: &str = "set-chord.said";
/// The variables of the example's lead word and its keys.
pub const SET_LEAD_VAR: &str = "lead";
/// The example's keys, joined.
pub const SET_KEYS_VAR: &str = "keys";
/// The variable naming a row in a note or a reader's name.
pub const SET_ROW_VAR: &str = "row";
/// The variable naming a module.
pub const SET_MODULE_VAR: &str = "module";
/// The variables of a range's two ends.
pub const SET_LOW_VAR: &str = "low";
/// The range's high end.
pub const SET_HIGH_VAR: &str = "high";
/// The variable a choice that is no word quotes its value by, as "Dashes (---)".
pub const SET_MARK_VAR: &str = "mark";
/// Arrange shortcuts' line over the tiles.
pub const SET_ARRANGE_LINE: &str = "set-arrange.line";
/// Arrange shortcuts' line once saved.
pub const SET_ARRANGE_SAVED: &str = "set-arrange.saved";
/// A ticked tile for readers: `$name`, then `$number`.
pub const SET_ARRANGE_TICKED: &str = "set-arrange.ticked";
/// The variable of a ticked tile's name.
pub const SET_NAME_VAR: &str = "name";
/// The variable of a ticked tile's number.
pub const SET_NUMBER_VAR: &str = "number";
/// Keyboard parts' group: a switch's name by its id with hyphens.
pub const SET_PARTS: &str = "set-parts";
/// What a part's name key ends with to name its hint.
pub const SET_PART_HINT: &str = "-hint";
/// The side block's hint while it is off: the tray opens Settings.
pub const SET_PARTS_SIDE_OFF: &str = "set-parts.side-off";
/// The preview's note: the parts that always stay.
pub const SET_PARTS_NOTE: &str = "set-parts.note";
/// The preview's room for word chips: `$count` and `$form` as a count's.
pub const SET_PARTS_ROOM: &str = "set-parts.room";
/// The preview chips' sample words, split at spaces.
pub const SET_PARTS_WORDS: &str = "set-parts.words";
/// About's version line: `$version`.
pub const SET_ABOUT_VERSION: &str = "set-about.version";
/// The same for a development build.
pub const SET_ABOUT_UNRELEASED: &str = "set-about.unreleased";
/// The version line, `$version`, with what Look now does, `$note`.
pub const SET_ABOUT_SAID: &str = "set-about.said";
/// About's footer note: its pages open in the browser.
pub const SET_ABOUT_BROWSER: &str = "set-about.browser";
/// What readers hear of a page the browser did not open: `$address`.
pub const SET_ABOUT_MISSED: &str = "set-about.missed";
/// About's footer note while a page of it did not open.
pub const SET_ABOUT_FAILED: &str = "set-about.failed";
/// The variable of the version.
pub const SET_VERSION_VAR: &str = "version";
/// The variable of the note after the version.
pub const SET_NOTE_VAR: &str = "note";
/// The variable of the maker's name.
pub const SET_MAKER_VAR: &str = "maker";
/// The variable of a page's address.
pub const SET_ADDRESS_VAR: &str = "address";
/// The Settings window's title, in the keyboard's language. It stays off `WINDOWS`: the guard spares it by this title,
/// and a capture may show it as any app's window.
pub const WINDOW_SETTINGS: &str = "window.settings";
/// The tray menu's Settings row.
pub const TRAY_SETTINGS: &str = "tray.settings";
/// The header's line: `$section` after the window's name.
pub const SET_HEADER: &str = "set-window.header";
/// The variable naming the section shown.
pub const SET_SECTION_VAR: &str = "section";
/// The header's Minimise.
pub const SET_MINIMISE: &str = "set-window.minimise";
/// The header's Close.
pub const SET_CLOSE: &str = "set-window.close";
/// The header's grip: click, move, click.
pub const SET_GRIP: &str = "set-window.grip";
