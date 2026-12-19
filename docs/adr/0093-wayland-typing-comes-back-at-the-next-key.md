# 93. Wayland typing comes back at the next key

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan; the owner's hands-on on Linux confirms it. Supersedes ADR-0075 decision 4's "off for the run".

## Context

- A refused, late or ended portal session left typing off until KeyXtend started again.
- GNOME ends every remote session when the screen locks (`inhibit_remote_access` in GNOME Shell 50's `main.js`). So after the first lock the keyboard typed nothing (seen in the test PC on 2026-12-17).
- Its orange sharing sign has a stop button that does the same, and a busy PC can answer the first portal call later than our wait.

## Decision

1. **The thread rests when a link ends, and the next use asks again:** a key, a shortcut, the language key or a scroll wakes it, and the kept restore token brings the link back without a dialog.
2. **That key waits for the link,** `back_ms` at most (`wayland.toml`), so it reaches the app as typed. One that finds an ask already under way is refused at once, so keys never pile up beside the system's dialog.
3. **Nothing asks unasked.** No timer and no unlock signal brings a link back, so one the user stopped stays stopped until they type, and a dialog they refused comes back only with their next key.
4. **The first call waits longer** (`wait_ms` is 10 s), as it starts the portal while a PC signs in. Only our own thread waits.

## Consequences

- The first key after an unlock takes a fraction of a second longer.
- A user who refuses the dialog sees it again when they type, as a keyboard without it types nothing.

## Alternatives

- **Ask again on a timer or at the unlock:** it would undo a stop the user just chose, and could show a dialog while nobody types; refused.
- **A notice with a "Try again" button:** one more click for someone who already clicked a key; refused.
