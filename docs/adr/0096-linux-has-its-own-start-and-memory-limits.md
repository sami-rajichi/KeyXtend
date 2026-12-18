# 96. Linux has its own start and memory limits

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's Linux budgets. Adds Linux's own v1 start and idle memory limits beside ADR-0070's; ADR-0070 stands for Windows, and its other limits hold on Linux too.

## Context

- ADR-0070 set v1's limits from Windows runs: start within 800 ms, idle memory within 130 MB of private working set and 170 MB of commit, idle CPU within 0.5 % of a core.
- `g8 linux` read start 0.58–0.87 s and idle memory 129–139 MB in the four Linux test sessions, after one shared OpenGL device took about 50 MB off (ADR-0095). Commit read the same as memory, and idle CPU 0.16–0.6 %.
- The test PCs draw in software, which costs memory and start time a real graphics card does not, and no real Linux PC has been measured yet.

## Decision

1. **Linux's own limits:** start within 1000 ms and idle memory within 150 MB. They live in `kx-gates-linux.toml` and take the place of `[g8]`'s two on Linux.
2. **The rest stays shared:** commit within 170 MB and idle CPU within 0.5 %, read from `[g8]`, so each of those numbers keeps one home.
3. **One home per number:** spec §10 names both Linux limits in rows of their own, and a kx-gates test holds the file equal to them.

## Consequences

- Today's readings pass, with about 10 MB and 130 ms of room for real PCs and their drivers.
- Idle CPU stays tight: one test-PC reading of 0.6 % was over it, so a later Linux run that reads over 0.5 % fails G8.
- A real Linux PC's run may tighten these limits again, as ADR-0070's goals stay goals here too.

## Alternatives

- **Windows' limits on Linux:** the test PCs read 1–9 MB and up to 70 ms over them, mostly from software drawing; cutting further would cost days for little; refused (owner).
- **No limit until a real PC is measured:** leaves Linux without a gate; refused.
