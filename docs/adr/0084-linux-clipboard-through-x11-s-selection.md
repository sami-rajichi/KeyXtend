# 84. The Linux clipboard goes through X11's selection

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan; the owner's hands-on on Linux confirms it.

## Context

- The history watches every copy while another app has the focus (ADR-0034). Our windows are X11 windows on every Linux session (ADR-0074).
- On Wayland an app sees the clipboard only while it has the focus, unless the compositor offers a data-control protocol. KDE and wlroots do; GNOME does not.
- GNOME keeps X11's `CLIPBOARD` selection in step with the Wayland clipboard at all times, in both ways. KWin does so only while an X11 window is active.

## Decision

1. **One route:** the watch, the reads and the writes use X11's `CLIPBOARD` selection on X11 and on Wayland, with XFIXES telling each change.
2. **We own what we write:** X11 keeps no copy, so a thread of ours answers for it while the app runs. Large copies go in pieces both ways.
3. **Copies left out:** a copy with the password managers' hint (`x-kde-passwordManagerHint`) is never read. Every write of ours carries the same hint but a kept one, beside the run's token of ADR-0073.
4. **The app's name** is told on X11 alone, from the process the server knows. On Wayland the selection's owner is the compositor.
5. **Copied files on a disk another machine or a program serves** are never looked at, so a lost network disk cannot hang the history.
6. **A copy told twice:** when an app closes, GNOME keeps its copy in one kind alone. A copy that holds only some of the last one's parts is that same copy, so the history hears nothing new.

## Consequences

- No new dependency and no permission dialog.
- **KDE on Wayland hears a copy only while an X11 window is active.** A data-control client closes that gap; it needs a new dependency, so it waits for the owner's word.
- A copy of ours ends when the app quits, unless the desktop's own clipboard manager kept it.

## Alternatives

- **The portal's clipboard:** it belongs to a remote-desktop session and shows a dialog for it; refused.
- **Klipper over D-Bus:** KDE only, and text only; refused.
