# 77. The Settings window fits the work area

- **Date:** 2026-12-12
- **Status:** Accepted (owner, 2026-12-12, with P15's plan). P13's 880×560 window becomes the largest size Settings takes; the rest of P13's Settings design stands.

## Context

- Settings was a fixed 880×560 window (`[settings] size_px`), so on a small work area its footer (pager, Save order, Add) fell off the screen.
- 1920×1080 at 200 % leaves about 960×492 logical pixels, and 1366×768 at 150 % about 910×464.
- ADR-0008 forbids scrolling, and the owner wants text to keep its size.

## Decision

1. **The size fits the work area.** The hub answers the window's size with its place: `size_px` cut to the work area less `edge_px` on each side, never under `least_px` (640×400). A smaller work area gets `least_px` at its start.
2. **It fits again when the room changes.** A new screen, scale or work area on the same screen refits the window, never during a move.
3. **Pages hold the rows that fit.** The page tells the hub how many slots fit at `slot_least_px` or more, its rows' notes counted. The hub pages Settings by the smaller of `[ui] page_rows` and that fit, at least 1; the fit is window state, never saved.
4. **Sub-pages fit their room.** Keyboard parts, Arrange, the lists, Translate and the others size their rows from the page's slot, and a preview shrinks to its room; no part draws past the footer.
5. **Text keeps its size.** A narrow window elides long texts; nothing zooms out or scrolls.

## Other platforms

- Linux and macOS take the same rules over their own `Screens` work areas (P15).

## Consequences

- At 200 % on a 1080p screen the window shows whole; at its least size each page holds fewer rows, and the pager shows more pages.
- The Quick tests check the cut sizes, 960×492 and 640×400, at scale 1 and 1.5, sub-pages included.

## Alternatives

- **Scale the whole window down:** text gets smaller than the owner can read comfortably; refused.
- **Scroll the page:** ADR-0008 forbids it; refused.
- **A second, compact design:** two layouts to keep alike for one case; refused.
