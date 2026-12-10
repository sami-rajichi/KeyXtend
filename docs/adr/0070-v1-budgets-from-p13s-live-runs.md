# 70. Version 1's budgets come from P13's live runs

- **Date:** 2026-12-05
- **Status:** Accepted (owner, 2026-12-05). Amended (2026-12-06) with the 40-round churn's outcome. Supersedes ADR-0021 decision 6's idle figures and spec §10's start time as v1's limits; they stay as goals. Spec §10's idle CPU of about 0 % becomes a goal too, under a v1 limit of 0.5 %. Replaces the churn judge ADR-0023 records, at most 3 MB of growth over 20 rounds, with one on the last 20 of 40 rounds. ADR-0021's "no growth", its way of measuring and its other decisions stand.

## Context

- Spec §10 asks for a cold start within 500 ms, and ADR-0021 set idle memory at 100 MB of private working set and 140 MB of private commit (owner, 2026-10-10).
- Since then nine phases added windows and modules. P13's windows made on first use (ADR-0068) won back much of it, but the live G8 of 2026-12-05 still read start 604 ms, idle 120.3 / 159.6 MB, after use up to 125.9 / 165.1 MB and idle CPU 0.47 %. The run before it, the second of 2026-12-04, read 764 ms and 0.16 %.
- G8's churn opens and closes Settings each round. Its whole-run growth read 23.4 MB of commit in the second run of 2026-12-04, rising through round 12 and then flat, and 26.4 MB on 2026-12-05, rising to the end, against a 3 MB limit.

## Decision

1. **v1's limits.** Cold start within 800 ms on the development PC, 1600 ms in weak mode (twice the start, as before). Idle memory within 130 MB of private working set and 170 MB of private commit; these also judge G8's readings after use. Idle CPU within 0.5 % of a core.
2. **The old figures are goals.** 500 ms, 100 MB and 140 MB stay in spec §10 as goals for after v1.
3. **No growth, judged on the tail.** G8's churn runs 40 rounds and judges growth on its last 20: the median of rounds 21–25 against that of rounds 36–40, within `churn_growth_mb` (3 MB). A steady climb faster than 0.2 MB a round fails, as the old judge's did; the whole-run growth is a reading that never fails.
4. **A longer mouse hold.** With 40 rounds, kx-gates counts up to about 21.6 minutes of mouse hold at worst (1,294,500 ms, headroom included), past the old 15-minute guard. So the guard now allows 25 minutes (`[mouse_guard] limit_ms`), and one click still takes the mouse back at once.
5. **One home per number.** The limits live in `kx-gates-p3.toml`, and a kx-gates test holds them equal to spec §10's v1 figures and each goal within them.

## Consequences

- The readings before this decision fall within these limits: start by about 200 ms, idle by about 10 MB and after use by about 4 MB.
- The 40-round churn ran in the live runs 4 and 5 ([test report](../test-reports/2026-12-06-p13-settings.md)). Its tail read 13.7 MB with Settings freed at each close, so Settings went back to staying made (ADR-0068), then 7.0 and 8.1 MB, against 3 MB.
- Run 5's scrolled commit also read 171.3 MB against 170. The owner accepted both misses for v0.9, and P14 ([item](../items/P14.md)) finds what each round keeps.
- G8's worst-case count of mouse hold grows from about 14.2 minutes with 20 rounds to about 21.6 with 40. A real run is far shorter: a live 20-round `g8 keyxtend` took about 5 to 7 minutes, and no 40-round run has been timed yet.
- Idle CPU read 0.47 % in the last run before this decision and 0.16 % in run 5 (0.62 % with PresentMon on), close to the 0.5 % limit, so even a small new idle cost fails G8.
- The goals stay visible, so a later phase that wins memory back can tighten the limits again.

## Alternatives

- **Keep 500 ms and 100 / 140 MB:** G8 fails on every run with the shipped feature set; refused.
- **Judge the last 10 rounds:** 10 rounds cannot tell 0.2 MB a round from noise of ±2 MB; refused.
- **Shorten each churn round to fit 15 minutes:** shorter waits risk false timeouts in the Settings steps; refused.
