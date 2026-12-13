# Security note: kx-platform-macos

- **Owner:** product owner
- **Last review:** 2026-12-13 (P15 foundation, from the code; then its review fixes: `DirsError`, the core check and the owner-only data folder)
- **Status:** Draft
- **Scope:** `crates/kx-platform-macos`: the macOS adapter's clock, folders and `ships.toml`. Every other port is `kx_platform::absent`, covered in `kx-platform.md`.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The adapter grants no capability; the kernel checks each module's own. | N/A |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The program's path and the per-user folder (`Library/Application Support` in `HOME`) | Sensitive (paths hold the account name) | Memory, in `AppDirs`; `DirsError` names no path | N/A | The session |
| The modules macOS offers (`ships.toml`) | Public | Compiled into the program | No | Built in |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| `HOME` from the environment | Only an absolute path is used; anything else fails to start | One read at start | No: pure rule, unit-tested |
| The running program's path | Must name a folder | One read at start | No |
| `ships.toml` | Compiled in; the shared parser refuses an unknown or repeated module id, any other key and a table without the core (the layouts and the keyboard) | Built in | No: unit-tested |
| A later copy's `--show` or `--quit` | The absent instance reaches no running copy, so a named command is refused with an error before anything starts | None | No: unit-tested (`copy::tests::blind`) |

## Threats (STRIDE-lite)
- **Spoofing:** none; the adapter talks to no other process.
- **Tampering:** a changed environment variable moves the per-user folder; it is the user's own account, as on Windows' known folder.
- **Logging / repudiation:** the adapter logs nothing.
- **Information disclosure:** paths stay in memory and never reach an error message or log. The app makes its data folder owner-only as it creates it (`kx_platform::owned`).
- **Denial of service:** a missing home folder stops the start with an error, never a panic.
- **Elevation:** no `unsafe`, no OS calls beyond the standard library, no new privileges.

## Findings
### Must fix (blocks Definition of Done)
None.
### Should fix (tracked issue)
None.
### Accepted (with reason)
- Every other port is absent, so only the core modules run; each real port gets its own row here with its hands-on check.
- One copy per session is not checked yet (`NoInstance`): every start runs, so two copies can run at once. A later copy's `--show` or `--quit` cannot reach a running one, so it stops with the error "this system cannot reach a running copy yet, so only a start with no argument works" (`copy::BLIND`), never a false success (`copy::begin`).
