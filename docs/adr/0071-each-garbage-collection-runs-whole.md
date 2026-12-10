# 71. Each garbage collection runs whole

- **Date:** 2026-12-05
- **Status:** Accepted (owner, 2026-12-05). Adds a variable beside ADR-0021's drawing variables, set the same way after the clear.

## Context

- `tst_snip_stack` began to crash Qt's test runner (an access violation in `QQmlConnections`) at scales 1 and 1.5 after a change that only added a fixture key. The change moved when the JS garbage collector ran, not what our code does.
- Qt 6.11.2 collects in steps of 5 ms by default. A step that falls while Qt makes a window over a base type, as `SnipStrip` over `Glow`, can miss the base type's non-visual children and reset their methods before the window is done. `QQmlConnections` then calls a method that is gone, with no null check.
- Evidence: `QV4_GC_TIMELIMIT=0` (whole runs) or `1000` passes and the default crashes; Qt's cross-validation mode reports the missed marks; a repro without our code (`tst_gc_hole.qml`) lost a child in 15 of 40 runs, and in none of 20 with whole runs.
- ADR-0068 makes windows while the app runs, so the app meets this too, not only the tests.

## Decision

1. **Whole runs.** `harden::GC_VARS` sets `QV4_GC_TIMELIMIT=0` after the clear, as ADR-0021's drawing variables are set, so no outside value picks it.
2. **Tests alike.** The Qt Quick tests run with the same value: the README's variable table and CI's Quick step set it, and a unit test holds both equal to `GC_VARS`. The device and root QML tests pin it as the app does.
3. **The repro stays.** `tst_gc_hole.qml` keeps the smallest repro. At each Qt upgrade it runs without the variable, also under Qt's cross-check; the pin goes only when neither finds anything (P15).

## Consequences

- A whole collection pauses longer than one step. Offscreen, in `tst_snip_stack`, whole runs took at most about 53 ms (mean about 16 ms), against forced finishes of step runs up to about 41 ms.
- The longest is over 3 frames at 60 Hz (50 ms), and G8's budgets (ADR-0070) were measured with step runs. Live run 5, with whole runs, read spec §10's key highlight at worst 14.0 ms, 0 dropped frames of 1130, and start and idle within ADR-0070's limits.
- The app logs `whole_gc` with the frame timing at start, so a measured run shows its mode.
- The Quick tests rely on the variable; a run without it may crash again.
- No QML changes, so a new window type over a base type is covered too.

## Alternatives

- **Hold `Glow`'s non-visual children in properties**, as `SnipApp` holds its children: the repro lost nothing so, but each new base type with such a child would be exposed again; refused.
- **Collect before making a window:** a full collection at each make, and the making itself can still start a step run; refused.
- **A newer Qt:** not yet; P15's Qt upgrade checks the repro first.
