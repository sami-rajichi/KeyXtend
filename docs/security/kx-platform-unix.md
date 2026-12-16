# Security note: kx-platform-unix

- **Owner:** product owner
- **Last review:** 2026-12-16 (P15, moved from `kx-platform-linux` and widened to macOS, from the code)
- **Status:** Draft
- **Scope:** `crates/kx-platform-unix`: the one running copy, the owner-only folder rule and the local calendar, for the Linux and macOS adapters.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The crate grants no capability; the kernel checks each module's own. | N/A |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The one-copy lock, socket and ending mark (`UnixInstance`) | Public (a process id) | `KeyXtend/` in `$XDG_RUNTIME_DIR` (Linux) or `$TMPDIR` (macOS, the user's own folder in `/var/folders`), a folder of mode 0700; each file 0600 | No | The run; the next copy that takes the lock removes a crashed copy's socket and mark |
| The local time offset | Public | Memory, for one call | N/A | One call |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| A later copy's command on `commands.sock` | The sender's user id (`SO_PEERCRED`, `getpeereid`) must be ours, else it is refused and logged without values; one whole word of `ui::Command`'s names, anything else ignored | One byte past the longest word, in one read that `read_ms` bounds in all | No: proptest over the decoder |
| `XDG_RUNTIME_DIR` or `TMPDIR` | Only an absolute path, else a plain error and an unchecked run. It must be ours with no group or other write bit, and the app's folder a real folder of ours with no group or other bits, both checked through handles; the lock and ending mark are opened relative to that handle, never through a link. Else the copy runs unchecked and hears no one | One read at start | No: unit-tested rule and link tests |
| The ending mark (`ending.pid`) | Digits alone, never 0 or past `i32::MAX`. The process it names is held first (pidfd, or a kernel queue that hears its end), then read again and checked: this user, this very program, not this process | 11 bytes | No: proptest over the parser |

## Threats (STRIDE-lite)
- **Spoofing:** another user cannot reach the socket in the 0700 folder, and the sender check refuses one that could. A process of the same user can send Show or Quit, as any program in the session can post the command on Windows.
- **Tampering:** a same-user process can write a false ending mark; the end only hits a process that runs our own program as us and is not this one, as Windows' ending window allows.
- **Logging / repudiation:** only fixed texts and the OS's error reach the log, never a command, a path or an id.
- **Information disclosure:** nothing secret is kept.
- **Denial of service:** a copy that connects and stays silent or sends slowly costs `read_ms` once per connection; ending a stuck copy waits a bounded time.
- **Elevation:** `unsafe` blocks, each with its `SAFETY` note: two in `calendar.rs` (`localtime_r` and reading the time it filled) and, on macOS alone, six in `instance/peer/macos.rs` (`getpeereid`, two kernel-queue calls that name no descriptor, `proc_pidpath`, `proc_pidinfo` and reading the struct it filled).
- **macOS reuse of a process id:** between the last check and the kill the process could end and its id be given again; the queue shows an end before the check, so the gap is a few microseconds, and macOS walks through its ids before it reuses one.

## Findings
### Must fix (blocks Definition of Done)
None.
### Should fix (tracked issue)
None.
### Accepted (with reason)
- The runtime folder is per user, not per session, so a second graphical session of the same user reaches the first one's copy.
