# 69. Long text draws by distance field, with grey edges

- **Date:** 2026-12-05
- **Status:** Accepted (owner, 2026-12-04), kept on its live gain; the owner's look check, Arabic included, passed at P13's hands-on check (2026-12-06). Narrows P3's choice of curve text for every text (`Label.qml`, after ADR-0013's ClearType note), a build choice no ADR recorded, for the text below only.

## Context

- Since P3 every text is drawn as exact curves with grey edges, as Qt's default text showed ClearType's colour fringes in our see-through windows.
- Curve text builds geometry per glyph, which costs memory for many words: Settings' pages and the clipboard panel's row titles hold the most.
- P8's harness found distance-field titles halved the clipboard panel's cost (open +35 MB instead of +76).
- Qt's distance-field text draws colour fringes by default too; with `QSG_DISTANCEFIELD_ANTIALIASING=gray` it is grey and near the same as curves (a live sample, 2026-12-04).

## Decision

1. **`LongLabel.qml`** draws plain text by distance field (`Text.QtRendering`), laid out unhinted as `Label` is and skipped by readers.
2. **Where:** every text of the Settings window, the Look page's cards and the clipboard panel's row titles.
3. **Where not:** the keys, the tips (Settings' too), the typing field and the keyboard's own parts inside Settings (the language key's designs, Translate's strip) keep `Label`'s curves.
4. **Grey edges.** `harden::DRAW_VARS` sets `QSG_DISTANCEFIELD_ANTIALIASING=gray` beside the render loop and depth buffer, after Qt's names are cleared, so no outside value picks the edges.
5. **It takes part in the shared device's check.** Like the other drawing variables, it must read back through Qt's byte read before the one graphics device is shared (ADR-0021).

## Consequences

- Live `g8 lang` (2026-12-04), in a run that freed Settings at each close, since dropped (ADR-0068): Settings' first open +27.9 / +30.4 MB against +51.9 / +87.3 with curves, and the clipboard panel open +36.9 / +51.6 against +46.3 / +74.3.
- `tst_long_text` checks which text draws which way, in English and Arabic.
- Each font keeps a glyph cache texture for distance fields; it is part of the readings above.
- If the variable fails to read back, each window makes its own device for the run; the device test proves it reads back on a real screen.
- If the owner's look check refuses it, the text goes back to curves in one change.

## Alternatives

- **Curves everywhere:** the memory above; refused while the gain holds.
- **Distance field everywhere:** the keys and tips are small and short, so curves cost little there and draw sharpest; refused.
- **Qt's native text:** ClearType fringes in see-through windows; refused, as in P3.
