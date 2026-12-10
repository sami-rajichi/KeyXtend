# 66. Freed memory goes back after a language change and when a big window goes

- **Date:** 2026-12-05
- **Status:** Accepted (2026-12-05), from P13's memory must-fixes (owner, 2026-10-16 and 2026-10-26). Adds four triggers to ADR-0023's give-back; its rule, port and decisions stand.

## Context

- ADR-0023 gives the heaps' free pages back once after a look change, after every shown window dropped its cached graphics.
- A language change rebuilds the keys' and texts' graphics as a look change does, but gave nothing back: the first switches to French and Arabic kept about 38 MB until the app ended (P7).
- The clipboard panel's close kept freed pages too: a harness found a give-back after each close kept commit flat over 60 opens (P8).
- P13 makes Settings and Snip's windows on first use and frees Snip's after each snip (ADR-0068), which leaves freed pages the same way.

## Decision

1. **A language change is a look change.** When the language of the keyboard's texts or of its keys changes, the hub runs the same give-back as for a look change, by one rule (`Hub::redrawn`), and back-to-back changes still merge into one.
2. **A window that goes gives back once.** After the window goes, and once its own `[ui]` wait ends, the app asks the `Memory` port once:
   - the clipboard panel's close, after `clip_give_back_ms`;
   - Settings' close, after `settings_give_back_ms`;
   - a snip's end, once Snip's windows are freed, after `snip_give_back_ms`.
3. **One timer type.** `crates/kx-ui/qml/GiveBack.qml` times each wait: it starts when its window goes and stops when the window comes back first, so two quick closes give back once.
4. **Tuning keys.** Each wait is 2000 ms by default within 100 to 60000 ms, one shared range; none shows in Settings.
5. **The gates wait for it.** `g8 lang` waits the running copy's own Settings and clipboard waits plus `[g8_lang] give_back_margin_ms`, and G24 waits its Snip wait plus `[g24] give_back_margin_ms`, before each memory reading after a close.

## Consequences

- Live (`g8 lang`, 2026-12-05): over 30 language switches, commit grew 3.0 MB after the first round (limit 5), and the first switches added about 25 MB (English +22.4, French +4.0, Arabic −1.0) against about 38 in P7.
- Each trigger costs one more call, under a few ms; a refused give-back warns once and stops nothing.
- A gate reads its copy's own `[ui]` waits, so a changed wait never needs a second edit in the gates.

## Alternatives

- **A give-back at every window close:** the small windows free little, and each call costs a page fault later; refused.
- **A working-set trim:** it hides memory from G8 without freeing it; ADR-0021 decision 6 refuses it.
- **One shared wait for every window:** each window's cost and reuse differ, so each owner tunes its own.
