# 67. One running copy ends on Quit, and a new start never waits for ever

- **Date:** 2026-12-05
- **Status:** Accepted (2026-12-05), from P13's live gate session (2026-12-04) and the project's rule that a start must never leave a user with no keyboard. Adds to the one running copy of P3 (`Instance`, ADR-0016's UI ports) what Quit and a later start do while a copy ends.

## Context

- One copy runs per user session: a session mutex and a message-only command window, to which a later start posts Show or Quit.
- In P13's first live run, Quit stopped the modules and hid every window, but the process never ended. The Settings window refuses every close, and `Qt.quit()` first closes every window and gives up when one refuses.
- That copy kept the mutex and its command window, so each new start from the Start menu handed it Show and ended. A user was left with no keyboard, and only an elevated Task Manager could end the uiAccess copy.

## Decision

1. **Quit always ends Qt's loop.** The app leaves Qt's loop with `Qt.exit(0)`, which no window can refuse. The stop order stays: modules, the UI, the tray and the kernel's thread, then the session.
2. **An ending copy stops listening.** At Quit, the kernel's thread first closes the command window (`Claim::deafen`) but keeps the mutex, and shows a message-only ending window instead.
3. **A start waits for an ending copy.** A later start that finds no command window keeps trying for `[ui] end_wait_ms` (10000 ms by default), then claims the session once the old copy lets go and runs a fresh keyboard. `--quit` waits the same way.
4. **A copy stuck after Quit is ended once.** Past `end_wait_ms`, the start ends the process behind an ending window, waits `[ui] kill_wait_ms` (2000 ms) at most, and runs a fresh keyboard, logging once without values.
5. **Aimed only at our own stuck copy.** It ends only a process that shows an ending window, runs this same program in this same session, is not itself, and still owns that window once opened. Every ending window is walked, so a fake one cannot hide the stuck copy.
6. **The aim is pure.** Which copy to end lives in `crates/kx-platform-windows/src/instance/aim.rs` over an `Os` seam, so it is tested on every platform; only the calls are Windows'.

## Consequences

- No start leaves a user with no keyboard, and no copy needs Task Manager or an admin prompt to end.
- A copy still saving after `end_wait_ms` loses at most its last unsaved change, and its tray icon may linger until hovered.
- A same-user program can create the session mutex first; the start then gives up after its tries and `end_wait_ms` and says another copy did not answer.
- One signed uiAccess copy ending another was not checked by hand: since `Qt.exit(0)`, no stuck copy can be made to end.

## Alternatives

- **Give up after `end_wait_ms`:** a user would be left with no keyboard; refused.
- **End any copy that does not answer:** a busy but healthy copy could lose its work; refused for a copy that took Quit and showed its ending window.
- **Let Settings accept the close:** any later window that refuses a close would bring the hang back; refused for `Qt.exit(0)`, which no window can refuse.
