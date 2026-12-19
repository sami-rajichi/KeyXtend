# 90. The macOS clipboard is watched through its change count

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), from P15's macOS adapter; a friend's Mac check after P14 confirms it.

## Context

- The history hears every copy while another app has the focus (ADR-0034). macOS tells no one of a copy: the pasteboard only counts its changes.
- An app may make its copy only when it is read, so a slow app holds whoever reads. The pasteboard must not be used from two threads at once.
- nspasteboard.org's marks are how password managers on the Mac ask to be left out.

## Decision

1. **A thread of ours looks at the count** every `poll_ms`, lets a new copy settle, then reads it. A copy that changes meanwhile is read again.
2. **Every read and write is on our own threads, one at a time**, never on the main one, so a slow app cannot freeze the keyboard.
3. **Copies left out:** any of nspasteboard.org's marks, or older apps' own (`clip.toml`), keeps a copy unread. Every write of ours carries them but a kept one, beside the run's token of ADR-0073.
4. **Hidden writes stay on this Mac:** they are kept off the user's other Apple devices.
5. **The app's name** is the running app the copy names, else the one in front, as other Mac clipboard tools do.
6. **Files on a disk another machine serves are never looked at.** The system's own list says which, without touching one.

## Consequences

- A copy is told up to `poll_ms` late, and the Mac wakes for a short look that often while the history is on.
- **A picture offered as TIFF alone is not kept yet:** the worker, which alone decodes pictures (ADR-0004), reads no TIFF. Most apps and the Mac's own screenshots offer PNG.
- Newer macOS may ask the user once before an app reads the clipboard; a refusal leaves the history off.
- Qt uses the same pasteboard from the main thread when text is copied in our own Settings. The two meet very rarely, and Qt's use is a moment.

## Alternatives

- **Reading on the main thread:** safe for the pasteboard, but a slow app would freeze every key; refused.
- **Asking the app in front through its menus:** needs a step per app; refused.
