# Settings writes: a restart against a live apply (P13 probe)

- **Date:** 2026-11-28. **Input for:** [ADR-0063](../adr/0063-settings-page-files-the-desk-writes-and-restarts.md) (how the Settings window writes values).
- **Short answer:** over the fakes, both paths cost 2 to 3 ms and are within noise of each other, under a millisecond apart here; the file save is most of it. The samples start in no time, so the real modules' own starts are not in these numbers.

## How this was measured
- Test: `cargo test -p kx-kernel desk_probe -- --nocapture` (`crates/kx-kernel/tests/kernel/desk_probe.rs`). It prints `desk_probe restart=<ms> live=<ms>` and asserts no times.
- Two sample modules on the fake platform, shaped like the real pair: `keyboard` provides the face, `ui` needs it.
- Restart: `Kernel::set_setting` on `[keyboard]` saves the value, then stops the UI and the keyboard and starts both again. The call returns once both run; the state events confirm it.
- Live: the UI's own `SettingsHandle::set` on `[ui]`, as its theme button saves today. It checks, stores and saves; nothing restarts.
- Not timed, a third path: `[kernel] disabled` goes through `Kernel::set_enabled`, which switches modules and their dependents on or off; `set_setting` refuses that key with `SwitchKey`. The Settings window's Features page uses it (ADR-0063).
- Each figure is the median of 7 writes. Debug test build, temp folder on this PC's data drive.

## Numbers on this PC
| Run | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Restart (ms) | 2.15 | 2.27 | 2.28 | 2.52 | 2.85 | 2.27 |
| Live (ms) | 1.91 | 2.10 | 2.16 | 2.36 | 2.45 | 2.58 |

## The pick per module
- **Live today:** these keys are changed by the module itself, written through its handle and applied in place.
  - `ui`: theme and mode. `keyboard`: size and place (`x`, `y`, `placed`).
  - `mouse`: `rclick`. `predict`: `on` and `learn`. `selection`: `translate_ok`. `vault`: `memory_checks`.
  - `snip`: the panel's rows, the save folder and the editor's place. `voice`: every key its panel sets.
- **Restart:** every other key, and all of `clipboard`, `layouts` and `scroll`. `[kernel]` restarts nothing: the log level and size apply at the next start, and the kept copies are read when used.
- No module listens to `SettingsChanged`. A value written from outside reaches a running module only through a restart today.
- So a live write from the Settings window needs a way into each module's own apply. Without one, the kernel restarts it.
- A restart reaches dependents: `[keyboard]` restarts the UI too, and `[layouts]` restarts the keyboard and the UI.

## Real modules, no windows (Task 5)
- Test: `cargo test -p keyxtend --test life desk_probe_real -- --nocapture` (`apps/keyxtend/tests/life/desk.rs`). It times `Kernel::set_values` over the shipped modules on the fake platform, without Qt, and asserts every module runs again, never a time.
- `[keyboard] repeat` restarts the keyboard and the ui; `[clipboard] history_key` restarts the clipboard history alone. The ui runs without Qt here, so both are timed.
- Each figure is the median of 7 writes. Debug test build, same PC.

| Run | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Keyboard (ms) | 10.61 | 10.30 | 10.08 | 10.54 | 10.05 | 10.55 |
| Clipboard (ms) | 2.80 | 2.98 | 2.87 | 2.81 | 2.71 | 2.77 |

- So a real keyboard write costs about 10 ms before any window redraws, and a clipboard write about 3 ms: far below a click's pace, so writes apply at once and the "Save, then restart once" fallback is not needed on time alone. Flicker is for the hands-on check.

## What a real-window G8 reading would add
- The time from a click to the keyboard drawn again after a real restart, with the real modules' starts, and whether its windows flicker.
