# Security note: kernel, settings and log

- **Owner:** product owner
- **Last review:** 2026-12-18 (P15: the rows the desk leaves out, ADR-0105, and the locked-data notice, against the code); 2026-12-05 (P13: the Settings desk, `set_values`, essential modules, the file's head line and a malformed version, ADR-0063); 2026-11-15 (P11 task 14 part b: `OpenFolder` and the folder reveal's port); 2026-11-05 (P9 Task 23: `Kernel::fresh`, `KeptOff` and `kept_copies`, ADR-0037); 2026-10-02 (P3)
- **Status:** Reviewed
- **Scope:** `kx-module-api`, `kx-kernel` (lifecycle, order, bus, registry, grants, `Kernel`, log), `kx-settings`, `kx-platform`. They run inside the uiAccess `keyxtend` process from P3 on. The test crates (`kx-platform-fake`, `kx-test-support`) and the tools never ship.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The kernel enforces capabilities for modules; it needs none itself. | N/A |

- A service is gated by the capability its provider stored, and a provider must itself hold that capability. Only the kernel builds `Grants`.
- An event may name a capability (`Event::CAPABILITY`). To subscribe to, intercept or publish it, a module needs that grant, on its `ModuleCx` and on every clone of its `Bus`; only the kernel's own handle is unlimited.
- Capabilities are policy inside one process, not a sandbox (ADR-0005).
- `kx-module-api` adds `OpenFolder` (P11, ADR-0046): it gates `FolderRevealKey`, whose `FolderPath` takes a plain absolute path only (a drive path on Windows, ADR-0062), with no part ending in a dot or a space, and prints none in `Debug` (`ports/reveal/tests.rs`).
- `kx-module-api` adds `Speech` (P12, ADR-0058): it gates `SpeechKey`, so `Microphone`, which Snip holds for its recorder's pass, no longer reaches speech (`the_microphone_which_snip_holds_for_its_recorder_never_reaches_speech`).
- `kx-module-api` adds `EditSettings` (P13, ADR-0063): it gates `SettingsDeskKey`, which the kernel serves before any platform service, and only `ui` declares it (`apps/keyxtend/tests/life/ships/desk.rs`). The desk reads and checks but writes nothing. The rows the app hides before the load (`hide_row`, ADR-0105) are left off its pages only; their values are still checked and kept.

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| `settings.toml`, `settings.previous.toml`, `settings.broken.toml` | Public (no secrets or API keys in P2) | Data folder (ADR-0015) | No | Until the user changes them; one previous and one broken copy |
| `logs/keyxtend.log`, `logs/keyxtend.previous.log` | Public (sensitive fields redacted) | Data folder | No | This run and the previous one, each capped at `log_max_mb` |
| Events and services passed between modules | Up to Sensitive, later (for example typed keys) | Memory only | N/A | Not kept; never logged by the bus or kernel |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| `settings.toml` | TOML parse; each module section checked by its own `validate`; unknown keys reset; version checked, with migrations | Read capped at `MAX_FILE_BYTES`; repair work bounded by the defaults' size; notices name at most `MAX_NAMED_KEYS` keys of at most `MAX_KEY_CHARS` characters; nesting capped at 80 levels (toml's default) | Property tests only (see Should fix) |
| A later copy's and the gates' read (`peek`, `peek_section`) | The same size cap; it never repairs, moves or writes the file. `peek_section` checks a section as the store does: a bad value gives its default, and a fault gives the defaults | `MAX_FILE_BYTES` | Unit tests |
| `[kernel]` section | `KernelSettings` with `deny_unknown_fields`; `log_level` from `LOG_LEVELS`; `log_max_mb` from `MIN_LOG_MB` to `MAX_LOG_MB`; no empty ids in `disabled` or names in `kept_copies` (P9) | As above | Property tests only |
| The app's call to `Kernel::fresh` in a hidden run (P9, ADR-0037) | The run starts from the defaults, reads and saves no settings file, and keeps the modules it names off for that run alone; switching one on is `KernelError::KeptOff` | One call at start | Unit tests |
| A section's `version` that is not a positive integer (P13) | It reads as the current version, so each value is checked and repaired alone, never the whole section | As above | Unit tests (`tests/store/load.rs`) |
| The Settings window's changes: `try_values`, then `Request::SetValues` and `Request::SetEnabled` through the app's drain, in process, and `[ui]`'s through the module's own handle (P13, ADR-0063) | `try_values` runs the owner's own check over its effective values and writes nothing; `set_values` checks the values together and stores all or none; neither may edit `[kernel] disabled` (`SwitchKey`); an essential module is never listed and never switched off (`Essential`); a refusal logs its keys and kind, never a value | One write per owner after `[ui] apply_ms` of quiet | Unit tests (`tests/kernel/desk.rs`, `features.rs`, `control.rs`) |
| Module code (validators, migrations, `start`, `stop`, bus handlers) | Each call runs inside `catch_unwind`; a panic fails that module alone | N/A | N/A |

## Threats (STRIDE-lite)
- **Spoofing:** no IPC or network in these crates. Module ids are fixed strings in the binary; a duplicate or reserved id is refused at `Kernel::add`.
- **Tampering:** a hand-edited or damaged settings file.
  - Each value is checked, and only a bad value resets. A damaged or oversized file is set aside as the broken copy, and the last good copy comes back.
  - A file another program holds or refuses (access denied, busy, or a Windows sharing or lock violation) is not damage: the app runs on defaults in memory, says so once, and never writes the file that run. Any other read error except "not found" still counts as damage.
  - A module writes only through its `SettingsHandle`, which `ModuleCx` binds to the module's own id, so it can never change another section or `[kernel]`. Each write passes the module's validator before it is stored and saved; `set_all` checks its values together and stores all or none.
  - The Settings window writes through the same store and checks: its desk only reads and tries, and its writes reach the kernel through the app's request queue, never a file of their own (P13). A saved file opens with one comment line (`FILE_HEADER`), which a load drops.
  - Saving writes a temp file, copies the good file to the previous copy, then renames the temp file over it in one step, so a crash never leaves half a file and the settings file is never missing. A file damaged while the app runs is kept as the broken copy, not overwritten.
- **Logging / repudiation:**
  - The redacting formatter prints `‹redacted›` for any field whose name contains a `SENSITIVE` part (`text`, `typed`, `chars`, `clipboard`, `password`, `secret`, `api_key`, `token`, `transcript`), whatever its case or separators.
  - Control characters, line separators and bidi controls (including the Arabic letter mark) are escaped, so no value can fake or reorder a log line. The table is `kx_module_api::HIDDEN_MARKS`, shared with notices.
  - The kernel logs a settings error by its kind only, never the file value; the bus logs only the event name and subscription id.
- **Information disclosure:** nothing is sent anywhere. Logs stay in the data folder.
- **Denial of service:**
  - A huge or deeply nested settings file: size cap, nesting cap, and repair bounded by the defaults (a 5,000-key section needs 5 checks).
  - A runaway log: writing stops at `log_max_mb` with one final line, and write errors never panic.
  - A panicking module: contained; the rest keep running, and a notice offers Try again.
- **Elevation:** the uiAccess process parses the user's own settings file (ADR-0004 keeps media and network parsing out, not the app's own settings).
  - The parser is memory-safe Rust with the limits above, and these crates forbid `unsafe`.

## Findings
### Must fix (blocks Definition of Done)
- Done: repair work on a large section was quadratic in the key count (a start-up hang); it is now bounded by the defaults' size.
- Done: sensitive field names matched only exactly; they now match by name part, ignoring case and separators.
- Done: bidi controls and line separators are escaped in log lines.
- Done: settings errors could quote a file value into the log; only the error kind is logged.
- Done (P3): a settings file locked by another program counted as damaged and could be set aside; it now runs on defaults and is never written that run.
- Done (P3): any module could subscribe to, intercept or publish any event; an event can now require a capability.
- Done (P13): a malformed section version reset every value of the section; it now reads as current, and only bad values reset.

### Should fix (tracked issue)
- A fuzz target for `Store::load` and the repair path (needs a nightly toolchain, so it waits for the owner's yes to install it). Until then, property tests cover repair and ordering.
- Done (P3, acf5816 and a22eb92): a file nested past toml's limit reads as damaged, never a stack overflow that would abort the uiAccess process at every start. Tidy D6 refuses any package that turns on toml's `unbounded` feature, which feature unification would spread to the whole workspace.
- Done (P3): the app installs a quiet panic hook that logs only the place, never the payload (`keyxtend.md`).
- Done (P3): redaction works by field name only, so text formatted into a log message would print in clear; typed text stays in `Redacted<T>`, and `kx-review` check 4 refuses such a `tracing` call on an input path.

### Accepted (with reason)
- Settings and logs are not encrypted: in P2 they hold no Secret or Sensitive data. ADR-0010 applies when a module stores such data.
- A same-user program can edit the settings file. It can already act as the user; the file is fully validated, so the worst case is a reset setting and a notice.
- Containment needs unwinding: no build profile may set `panic = "abort"` (ARCHITECTURE.md).
- A same-user program can turn `settings.toml`, its copies or `logs` into a link or junction. The app then reads and writes with the user's own rights, which that program already has; uiAccess gives no extra file access.
- A settings path that blocks a read (a link to a pipe, a held oplock) stalls start-up before any window. It is no worse than a same-user program editing the file.
