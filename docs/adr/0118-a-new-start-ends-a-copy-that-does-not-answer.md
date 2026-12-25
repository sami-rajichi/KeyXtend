# 118. A new start ends a running copy that does not answer

- **Date:** 2026-12-23
- **Status:** Accepted (2026-12-24), from P14's work on a keyboard that hangs. Completes ADR-0067 and replaces one of its answers: "End any copy that does not answer: refused".

## Context

- One copy runs per user session. A later start hands it Show, Settings or Quit and ends (ADR-0067).
- Until now a command counted as taken once it was posted. A copy whose windows hung still had its command window on another thread, so each new start handed it Show and left.
- Somebody whose only keyboard is KeyXtend was then trapped: they could neither type nor start a new one.
- ADR-0067 refused to end a silent copy, as a busy but healthy one could lose its work. An answer from the right thread, and a long wait, tell the two apart.

## Decision

1. **The part that carries a command out answers it.** The Qt thread, which shows the windows, answers Show and Settings after it did them. The kernel's thread answers Quit by closing the command window, as it did before. While there is no keyboard to type on, as when the kernel's thread starts its module again, that thread must answer Show and Settings too.
2. **No answer for the whole `[ui] end_wait_ms` means a hang.** The new start then ends that copy once, waits `kill_wait_ms` at most, runs a fresh keyboard and logs one line without values. `--quit` does the same and starts nothing. A late answer within the wait counts. A refused end is tried once more after `kill_wait_ms`, as another start may be ending that copy in the same moment.
3. **A slow start is not a hang, but a start may hang too.** From the moment a copy listens until its keyboard, or the bubble that stands for it, drew its first frame, it answers each command at once, for `[ui] start_wait_ms` (60000 ms by default) at most. No other window's frame counts, as the tray's picture draws long before the keys do. When neither shows, as after Close, the start is over as soon as the windows know it. Past that time it answers as in point 1, so silence ends it like any other copy. A command it kept back is still carried out once, and answered once Qt's loop runs. Windows made again after a lost graphics device are a start with its own set time.
4. **A command goes to one copy once.** The start then only looks for the answer. Only when that copy stops hearing does the command go to the next one, for `send_tries` copies at most.
5. **Same aim as before.** Only a process of this same program, in this session or as this user, that still owns the window or lock file it was reached by, and never the start itself.
6. **The answer needs nothing from a thread that hangs.**
   - On Windows, the start puts a property on the command window and the running copy takes it off. Windows keeps properties itself.
   - On Linux and macOS, the running copy writes a byte once it heard the command and one once it was taken. Its lock file names its process.
7. **An older version counts as having taken the command.** Its window has no mark, and its socket closes with no byte.

## Consequences

- A hang of the windows, the kernel's thread or the command thread no longer leaves a person with no keyboard: click KeyXtend again and wait about ten seconds. In a copy that hangs as it starts, this works once `start_wait_ms` is over.
- Two copies are still never ended: one run from another folder, such as a portable one beside an installed one, as it is not this same program, and one with higher rights, as Windows refuses. The new start gives up after about twelve seconds, or after one, and tells only standard error.
- A copy that is ended loses its last unsaved change, and a mouse button or modifier it held stays down until the next real press (`docs/items/F18.md`).
- `--quit` now returns once the old copy has gone, not at once. Only a copy still in its start's set time, or an older version, is asked and not waited for.
- A copy that stops hearing within the wait gets the whole wait again from there, so a start may wait twice `end_wait_ms`.
- A kernel's thread that hangs while the keys still type is left alone by a new start, as the person can type. `--quit` ends that copy.
- A long job on the kernel's thread looks like a hang to `--quit`: turning Quick-fill off during a backup waits for that job, up to `[vault] vault_ms` (20 s), and `--quit` ends the copy after `end_wait_ms`. The backup's old file stays whole.
- A hang of a module's own thread is not seen while the windows still work.
- On macOS a stream that closes before the command was heard reads as an older version's, so a start that meets a copy in that very moment of its end leaves without a keyboard. A second click starts one.
- Setting `end_wait_ms` to 0 leaves only the tries, about one second, so a busy copy could be ended.

## Alternatives

- **Answer at once for as long as a start takes:** a copy that hung as it started would then block every new one for ever; refused.
- **Ask Windows whether the window hangs** (`IsHungAppWindow`): it sees only the thread of the asked window, not the kernel's, and Linux has nothing like it; refused.
- **Post the answer back to the start:** Windows drops messages and events from a program of a lower level, so a start as administrator would hear nothing and end a good copy; refused.
- **Ask the person first:** they may have no way to answer; refused.
