# 68. Windows made on first use

- **Date:** 2026-12-05
- **Status:** Accepted (2026-12-05), from P13's live runs and the owner's choices of 2026-12-04. Amended (2026-12-05): Settings kept after its first ask. Amended (2026-12-06) with G24's outcome. Supersedes P12's making of Snip's windows at start, a build choice no ADR recorded; ADR-0056 decision 8 (each capture window shielded before it first shows) stands.

## Context

- P13's first live G8 run missed its budgets: start 890 ms, idle 133.3 / 172.6 MB (working set / commit) and idle CPU 2.03 %.
- A diagnosis found much of it in windows QML made at start and kept hidden: Snip's six capture windows and their shadows (P12), the Settings window (P13), and the banner, the selection strip and the dictation bar. Offscreen, the Snip and Settings windows held about 10.4 of the 22 MB of cold growth since P8 and about 87 ms of the start; the rest of the live +480 ms over P7's 407 ms was not split.
- A hidden window keeps everything it drew, and Qt drops no cached graphics for it, so Settings' first open kept about 84 MB of commit until the app ended.
- The record bar's dot pulsed for ever in its hidden window, which made the idle CPU.

## Decision

1. **A host makes each window.** A Loader makes a window only at the first hub state that shows it, read in one place per window (`SelNames.shows`, `VoiceNames.shows`, `SnipNames.shows`).
2. **Settings is made at its first ask and kept** (`SettingsHost`): a close only hides it, and a later ask shows the same window where the hub keeps its page and place. Freed at each close, it still grew in the live 40-round churn, about 0.9 MB a round over rounds 21–40 (median 266.4 → 280.1 MB commit; whole run 234 → 288), and about 12 / 18 MB stayed after each close's give-back anyway.
3. **Snip's windows are made at each snip and freed once its view rests** (`SnipHost`): nothing shows, no frozen screen and no save on the system dialog. Each capture window shields itself as it is made, and the first view reaches them only once all are made, so none can show unshielded.
4. **Kept once made:** the notice banner, the selection strip and the dictation bar (`NoticeHost`, `SelHost`, `VoiceHost`). A notice that waits with no banner stays queued in the hub, so none is lost.
5. **The shadow first.** A made window's first show waits one loop pass, so its shadow, its owner, is made and shown first; the `tint` test checks that order on a real screen.
6. **An animation runs only while its window shows,** as the record bar's dot now does.
7. **Memory goes back** after Settings' close and a snip's end (ADR-0066). At Settings' give-back, the hidden window drops Qt's cached graphics too (`QQuickWindow::releaseResources`) and keeps its scene for the next open.

## Consequences

- Live, three runs (2026-12-04 and 05), each with the step before. Start, idle and idle CPU come from `g8 keyxtend`, and Settings' two rows from `g8 lang`'s look step:

  | Reading | Before | Settings and Snip on first use | All five on first use |
  |---|---|---|---|
  | Start | 890 ms | 764 ms | 604 ms |
  | Idle, working set / commit | 133.3 / 172.6 MB | 123.2 / 163.0 MB | 120.3 / 159.6 MB |
  | Settings' first open | +51.9 / +87.3 MB | +27.9 / +30.4 MB | +19.1 / +22.3 MB |
  | Kept after Settings closed | +71.2 / +83.6 MB | +28.4 / +31.5 MB | +15.9 / +19.8 MB |
  | Idle CPU | 2.03 % | 0.16 % | 0.47 % |

- The second column also has distance-field text (ADR-0069) and the dot fix.
- Each first use pays its make, offscreen: the banner 3–5 ms, the strip 1–4 ms, the bar 6–8 ms, Settings about 21 ms at its first open, and Snip 68–85 ms per snip.
- G8's churn opens and closes Settings each round. Freed, it ended lower than kept before the other windows moved to first use (about 266 MB commit against 313–320) but still climbed, so Settings stays made after its first ask (decision 2, ADR-0070); kept, run 5's churn read 229 → 262 and 237 → 280 MB.
- The table's Settings rows were read while it was freed at each close.
- Freeing Snip's windows gave back little offscreen (about 0.6 MB). Live, G24 read memory back within 1.2 MB of idle after a snip, so they stay freed.

## Alternatives

- **Keep every window made at start:** the budgets above failed; refused.
- **Make the remaining hidden windows after the first frame, asynchronously:** kept as the next step if start still misses.
- **Free Settings at each close:** built first (2026-12-04); the live churn still grew and each close gave back little, so it went (decision 2).
- **ADR-0021 refused making pop-ups only while shown** (45–55 ms a show, and a handle leaked per device made). That no longer holds for these windows: each adopts the one shared device, so none makes a device of its own, and each make (1–85 ms, above) comes once per use, not per tip. Tips stay made, as before.
