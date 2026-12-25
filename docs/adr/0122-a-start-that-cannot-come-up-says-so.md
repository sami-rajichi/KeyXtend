# 122. A start that cannot come up says so, with the system's own message

- **Date:** 2026-12-25
- **Status:** Proposed (2026-12-25), from the last review before 1.0. Replaces one consequence of ADR-0118, "tells only standard error", and adds one exception to ADR-0013's rule that no window of ours takes the focus.

## Context

- A release build has no standard error, and a later copy never opens the log (ADR-0118). A start that failed was silent: the person clicked the icon and nothing happened, each time.
- It can happen: an antivirus takes away a part of Qt, or another copy hangs with full powers and Windows keeps the new one from ending it.
- KeyXtend may be the person's only keyboard. They then need to know that it failed, and where the system's own keyboard is.

## Decision

1. **One plain message of the system itself.** It says that KeyXtend could not start and where the system's own on-screen keyboard is. It has one button, and it needs no Qt, font or file of ours.
2. **Only for a start whose windows never came up.** The windows did not load, the system's adapter did not open, or another copy neither answered nor could be ended. Once the windows loaded, no later end shows it.
3. **Only for a copy that was to show.** Quit shows nothing, nor does a command line the app refuses, a hidden run (ADR-0037) or a build people never get (`SHIPPED`).
4. **At most one per start,** at one place: the end of the program's `main`, after this copy let go of the session, so a second click can try again while the message is up.
5. **In the system's language** (English, French or Arabic), as its button and title bar speak it, and as the tray's menu does (ADR-0020).
6. **Behind a port, `Alert`.** Windows shows its message box. Linux and macOS have none yet, and only the log says so.

## Consequences

- The message takes the focus and stands in front of other windows. No keyboard of ours runs then, so nobody is interrupted while typing with it.
- A start that hangs, or a crash while starting, still says nothing (ADR-0118's wait and the book's page "It does not open at all" serve those).
- When Qt's own platform part is missing, Qt ends the program itself with its own message in English.
- A program of the same user that keeps KeyXtend from starting (`docs/security/keyxtend.md`) makes this message show at each start.

## Alternatives

- **Open the system's keyboard for the person:** a program they did not ask for; refused. The message tells the way.
- **A window of our own without Qt:** more code with full powers for a rare case; refused.
- **A Windows notification:** it goes away by itself and may be switched off; refused.
