# 99. Linux's selection chips come from the accessibility bus

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's Linux checks. Extends ADR-0041 to Linux and ADR-0086's bus to selections.

## Context

- The chips need the focused box's kind, whether its selection holds text, and its line boxes on the screen (ADR-0041). Windows gives them through UI Automation.
- On Linux, AT-SPI 2 tells the selection (`Text.GetSelection`) and its boxes (`GetRangeExtents`, `GetCharacterExtents`), the same bus the field watch uses (ADR-0086).
- On Wayland an app does not know where its window is. GTK 4 refuses screen boxes, and Qt tells its window boxes as screen boxes (GNOME Text Editor and KWrite, 2026-12-18). X11 apps, also under XWayland, tell true screen boxes.

## Decision

1. **One watch over AT-SPI** (`selection::LinuxSelectionWatch`), under the shared run `kx_platform::selection`, with its own ears that also hear `object:text-selection-changed`. KDE's apps send no such event, so a caret's move stands for it, and one heard before any focus starts the watch on its box. GNOME's shell takes the focus as a menu closes and the app never tells that it got it back, so another app's change in a box that holds the focus is followed too.
2. **Kinds:** a password box, a box of one line that shows marks, and an app that tells half are closed; a terminal by its role; editable by its state; anything else read-only, as a page.
3. **Boxes:** the selection's whole box, cut into its first and last lines by its first and last characters' boxes, each line across the whole box, as an Arabic line runs from the right. On Wayland a box counts only when its screen box differs from its window box.
4. **No place, by the keyboard:** when a selection's place cannot be trusted, as in most Wayland apps, the look says so (`SelSpot::unplaced`), and the strip sits at the keyboard's edge, or the bubble's (owner, 2026-12-18), above any notice of ours there; with neither shown it does not show. Windows and macOS never set it.
5. **Clipboard check:** the Paste chip asks the X server whether `CLIPBOARD` has an owner, or the compositor through data control where ADR-0098 applies; never another app.

## Consequences

- On X11 the chips sit beside the text, as on Windows, where the app tells screen places, as GTK 3 apps do. GTK 4 apps never tell them and KWrite tells boxes with no height, so theirs sit by the keyboard on X11 too, as most apps' do on Wayland.
- On Wayland a bare caret gives no Paste chip in an app that hides its place, as the strip cannot tell one caret from another there.
- Translate reads at most its cap of the selection, at its click, as on Windows.

## Alternatives

- **No chips where the place is hidden:** most Wayland apps would show none; refused (owner).
- **Asking the compositor where windows are:** GNOME offers no such call, and KWin's needs a script; refused.
