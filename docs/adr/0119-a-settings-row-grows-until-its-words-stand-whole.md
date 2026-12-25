# 119. A row in Settings grows until its words stand whole

- **Date:** 2026-12-23
- **Status:** Accepted (2026-12-23), from the book's pictures (P14). It takes back point 5 of [ADR-0077](0077-the-settings-window-fits-the-work-area.md), "a narrow window elides long texts"; the rest of that one stands.

## Context

- The least window is 640 units wide, which leaves a page 408. Beside a wide control the words of some rows had less than 50 units there, and about 60 rows ended in "…", some at the usual 880 too.
- A hint is the only place that says what a setting does, and nothing opens the rest of it: a tip needs a hover that not everyone can hold, and ADR-0008 forbids scrolling.
- Only the window knows how wide a word is in the look's fonts, while the hub decides what a page holds.

## Decision

1. **A row takes the slots its words need.** Where one slot would cut them, it takes two or more, a page at most.
2. **The control goes under the words** where it would leave them less than half of the row beside it. The keys of a set show their words alone where their icons do not fit beside them.
3. **The window measures, the hub pages.** The hub gives every row of the list that shows (`list`); `SetGauge.qml` lays each one out unseen, with its hint and with what it says now, and the window hands back those that need more (`grow`). The hub keeps them as window state, never saved, and pages by them.
4. **It measures once** for a list, a size, a scale, a look and its fonts, never after a click, so no row moves under the pointer.
5. **A note under a row** takes the lines it needs too, and a page's actions show their icons alone where their words would reach the pager.
6. **Text keeps its size,** and nothing scrolls, as before.

## Consequences

- Narrow windows have more pages. At the usual size only few rows grow, such as the French one for the password check in two of the themes.
- `tst_settings_whole.qml` holds every word of every row whole, in three languages and themes, at four sizes down to the least.
- What the window sends is checked as any other input of the hub (see the [security note](../security/kx-ui.md)).

## Alternatives

- **Shorter hints:** they would say less to everyone, and the least window would still cut some; refused.
- **A tip with the whole text:** it hides the row below and needs a hover; refused.
- **Smaller letters:** refused by ADR-0077.
- **The hub counts letters:** it does not know the fonts, so it would be wrong in Arabic first; refused.
