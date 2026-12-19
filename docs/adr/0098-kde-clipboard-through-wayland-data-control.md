# 98. KDE's clipboard goes through Wayland's data control

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's KDE checks. Supersedes ADR-0084 decision 1 where the compositor offers `ext-data-control-v1`; GNOME and X11 keep X11's selection.

## Context

- KWin shares copies with X11's selection only while an X11 window is active (ADR-0084), and our windows never take the focus. So on KDE Wayland the history missed copies made in Wayland apps, and our writes did not reach them.
- KWin 6.6 offers `ext-data-control-v1`, the staging protocol that lets a client see each copy and set the clipboard without the focus. wlroots compositors offer it too; GNOME does not.
- `wayland-client` and `wayland-protocols` are pure Rust and MIT; the protocol's own notice is HPND (owner, 2026-12-18).

## Decision

1. **The route:** on a Wayland session whose compositor offers `ext_data_control_manager_v1`, the watch, the reads and the writes use it; anywhere else they use X11's selection as before.
2. **Two connections:** the watch and the writer each hold their own connection and thread, so our writer answers our watch's reads; a text read connects for that one read.
3. **The same rules:** formats, size cap, the password managers' hint, our token and marks, and a copy told twice come from the shared rules and `clip.toml`, so both routes tell the same notes.
4. **Bounded pipes:** each transfer is a pipe read or written within `reply_ms` per piece, never past the cap plus one byte.
5. **No app name:** the compositor names no client, so no app is told, as on Wayland before.

## Consequences

- On KDE Wayland the history hears every copy, and an insert pastes into Wayland apps.
- Seven new crates, all pure Rust, built into the Linux app.
- A compositor that drops the protocol ends the watch with a log line; the next write connects again.

## Alternatives

- **X11 alone, as ADR-0084:** misses copies on KDE Wayland; refused (owner).
- **The portal's clipboard:** it belongs to a remote-desktop session and asks the user; refused, as in ADR-0084.
- **`wl-clipboard` run as a program:** not installed by default and one process per read; refused.
