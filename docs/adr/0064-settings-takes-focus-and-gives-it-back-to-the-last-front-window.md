# 64. Settings takes focus and gives it back to the last front window

- **Date:** 2026-11-28
- **Status:** Accepted (2026-11-28), from the P13 design the owner approved; the focus tracking is the builder's call. Amended as built (2026-12-05). Adds to ADR-0013's window rules which window Settings gives focus back to and a cap on the window guard's lift-back, and to ADR-0020 that our own windows never count as the one in front; it supersedes no record, as the focus token taken at start-up was a P3 build choice.

## Context

- ADR-0013 makes the full Settings window the one normal, focus-taking window, spared by the window guard, and says it gives focus back when it closes. It does not say to which window.
- As built in P3, the hub takes a focus token once, when `Hub::new` starts, and every guard run gives focus back to it (`hub/face.rs`). Hours later it may name a closed window, or a handle the system gave to another one (`docs/security/kx-platform-windows.md`).
- With Settings in front, the layout source would read our own thread's layout, so the keyboard would switch to the language of our window instead of the app the user types into (ADR-0020).
- The guard lifts a window that left the topmost band straight back. A program that keeps dropping ours could hold the guard in a loop (`docs/security/kx-platform-windows.md`).

## Decision

Decided with the owner on 2026-11-28; the design is [`2026-11-28-settings-design.md`](../superpowers/specs/2026-11-28-settings-design.md) (Opening and the window; How it works, Focus).

1. **The one activating window.** Settings is a normal window, not topmost, with its own taskbar icon, spared by the window guard (ADR-0013's exception). It is owned by no window, so closing it never activates the keyboard. Every other window we own stays non-activating.
2. **One copy.** A second open, from the side block's gear key or the tray's Settings item, brings the same window forward.
3. **The last front window.** The `WindowGuard` port answers the last front window that is not ours (`last_front`). The Windows adapter notes it from the tray's front-window hook and the layout reader, and `give_back` finds it afresh at each call, after a guard run and when Settings closes. The hub keeps no token.
4. **Never a stale window.** If that window is gone, focus goes to the next live window that is not ours, never to a stale one. With none in reach, nothing gets it and the system picks.
5. **The layout reader skips our windows.** With Settings in front, the front-layout reader reads the last front window that is not ours, and the language key's switch asks that window. The keyboard keeps the language of the app the user typed in, as ADR-0020 decision 1 asks.
6. **The lift-back has a cap.** Past `[ui] lift_max` lifts within `[ui] lift_window_s`, the guard pauses lifting, logs once, and starts again after that window. A one-shot timer then lifts a window still down, so nothing stays buried. The cap is counted on the injected clock.

## Consequences

- Focus goes back to the app the user last typed in, also hours after start, and the keyboard's language does not follow Settings.
- While the cap holds, a program that keeps covering our windows stays above them for up to `lift_window_s`. The log line says the cap was reached and names no window title.
- The tracked window is a handle kept in memory only; it is never logged or saved.
- Only a window the user can type in is noted: another app's, shown, not cloaked, titled, no tool window, not minimised and not the desktop. An untitled main window is never noted, so focus and the language pass over it.
- While Settings is in front, the keyboard's typing and shortcuts map keys with the last app's layout too.
- macOS and Linux track their front window in their own adapters (P15).

## Alternatives

- **Keep the start-up token:** hours later it may name a closed or reused window; refused.
- **Ask the system at close for the window under Settings:** our own topmost windows lie between, and it may be a window the user never typed in. Refused as the first choice; decision 4 falls back to the next live window only when the tracked one is gone.
- **No cap on the lift-back:** a program that drops our window in a loop would keep the guard busy without end; refused.
