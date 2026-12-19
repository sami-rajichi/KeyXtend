# 88. macOS reads the focused box through accessibility elements

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), from P15's macOS adapter; a friend's Mac check after P14 confirms it.

## Context

- Word suggestions need to know which box is in use, and a few words before its caret (ADR-0033). Windows asks UI Automation, Linux the accessibility bus (ADR-0086).
- macOS gives both through the accessibility elements VoiceOver uses, under the permission the user already gave so that keys can be typed.

## Decision

1. **The app in front is heard through its own focus notices**, and a change of app through the workspace's. Each only wakes our thread, which then looks for itself, so no app is ever asked from the main thread.
2. **A box is read only when it is a text role, can be written, and bears no password mark.** A terminal's boxes are never read, nor is any box while an app holds the keyboard for a password (`IsSecureEventInputEnabled`).
3. **Apps built on a browser engine are asked to tell their pages** by the attribute each listens to (`ax.toml`): Electron's by all, the one VoiceOver sets by the browsers named.
4. **Every wait is the run's own read limit**, so an app that hangs costs one look.

## Consequences

- Suggestions work wherever VoiceOver can read a text box, with nothing more to allow.
- A browser asked to tell its pages does a little more work while KeyXtend runs.
- An app that tells nothing gives suggestions from the keys typed alone.

## Alternatives

- **Looking at the focus many times a second:** wakes the Mac for nothing; refused by the idle budget (ADR-0070).
- **An input method of our own:** would replace the user's input source; refused.
