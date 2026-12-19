# 107. The mouse hook takes a mouse at rest, and only for the user in front

- **Date:** 2026-12-19
- **Status:** Accepted (2026-12-19), from the independent review at P15's end. Completes ADR-0100.

## Context

- The kernel gives a grabbed mouse's events to the hook alone. A mouse grabbed while a button is down never shows the desktop that button coming up, so it stays pressed. A click that switches a mouse key on is such a moment.
- A grab and an opened mouse outlive the right to open it. After "Switch user" the first user's hook would go on reading the mouse and deciding the other user's clicks.
- The guard gave the mice back after a stall but left the copies, so a button held down on one stayed down.

## Decision

1. **Only at rest:** a mouse with anything down is opened and waited on, not grabbed; the desktop hears it meanwhile. It is grabbed as soon as all is up, and given back when something went down in that very moment.
2. **Only for the user in front:** the system takes the right to open a mouse away from a user who leaves the front. The hook hears that on the device folder, lets go of each such mouse with what it held, and takes it again when the right returns.
3. **The guard takes the copies away too,** after every mouse is back; the kernel then lets go of what they held.
4. **Every copy offers the three buttons,** so a one-button device can still give a right-click.

## Consequences

- The first click after a mouse key is switched on ends before the hook decides anything.
- A user in the `input` group may always open mice, so their hook stays on after "Switch user"; KeyXtend never puts anyone there.

## Alternatives

- **Grab at once and play the release on the copy:** the desktop ties a press to its device and ignores a release from another; refused.
- **Hear the user switch from the login service:** a second source for what the mice's own rights already say; refused.
