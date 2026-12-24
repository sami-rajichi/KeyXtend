# Security note: kx-platform-unix

- **Owner:** product owner
- **Last review:** 2026-12-23 (P14, the answer over the socket and the id in the lock file, from the code); 2026-12-16 (P15, moved from `kx-platform-linux` and widened to macOS, from the code); 2026-12-17 (the worker's start, the word packs and what both key guards share, from the code); 2026-12-18 (the socket thread's stop on macOS, from the code); 2026-12-18 (the spare wrap key, from the code)
- **Status:** Draft
- **Scope:** `crates/kx-platform-unix`: the one running copy, the owner-only folder rule, the local calendar, the word packs, the worker's start and what both key guards share, for the Linux and macOS adapters.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The crate grants no capability; the kernel checks each module's own. | N/A |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The one-copy lock, socket and ending mark (`UnixInstance`) | Public (a process id in the lock and the mark) | `KeyXtend/` in `$XDG_RUNTIME_DIR` (Linux) or `$TMPDIR` (macOS, the user's own folder in `/var/folders`), a folder of mode 0700; each file 0600 | No | The run; the next copy that takes the lock removes a crashed copy's socket and mark |
| The local time offset | Public | Memory, for one call | N/A | One call |
| The worker's path and the variables it gets (`UnixSpawner`) | Sensitive (paths hold the account name) | Memory, for one start; neither type has a `Debug` that prints them | N/A | One start |
| A worker's asks and replies | Up to Secret, by job | Two pipes only the two processes hold; the frames are `kx-ipc`'s | No | One ask |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| A later copy's command on `commands.sock` | The sender's user id (`SO_PEERCRED`, `getpeereid`) must be ours, else it is refused and logged without values; one whole word of `ui::Command`'s names, anything else ignored | One byte past the longest word, in one read that `read_ms` bounds in all | No: proptest over the decoder |
| The running copy's answer on that stream (ADR-0118) | One byte at a time: taken, heard, or anything else, which counts as heard; a stream closed with no byte is an older version's | Read without waiting, for `[ui] end_wait_ms` in all | No: tests over real sockets |
| `XDG_RUNTIME_DIR` or `TMPDIR` | Only an absolute path, else a plain error and an unchecked run. It must be ours with no group or other write bit, and the app's folder a real folder of ours with no group or other bits, both checked through handles; the lock and ending mark are opened relative to that handle, never through a link. Else the copy runs unchecked and hears no one | One read at start | No: unit-tested rule and link tests |
| The ending mark (`ending.pid`) and the lock file's id | Digits alone, never 0 or past `i32::MAX`. The process it names is held first (pidfd, or a kernel queue that hears its end), then read again and checked: this user, this very program, not this process. On Linux a program whose file is gone still counts by its whole path, as an update takes the file from the copy that runs (the kernel's ending in `instance.toml`) | 11 bytes | No: proptest over the parser |
| The variables a worker inherits | Only the names `worker.toml` keeps, none of which may start as a loader's, an allocator's or the engine's (`banned`, unit-tested); the search path is the system's own | One read per start | No: unit-tested rule |
| `/proc/<pid>/status` of our own worker | Two named lines, digits alone; a status without `NoNewPrivs: 1` ends the worker unasked | One small kernel file per read | No: unit-tested parse |
| A word pack file (`UnixWordPacks`) | A real file only, opened without waiting on a pipe; its readers check every offset | 1 byte to `MAX_PACK_BYTES` | Its readers, in `kx-mod-predict` |
| The spare wrap key file (`Spare`, ADR-0097) | Its folder is opened through a handle and must be ours with no group or other bits; the file opens relative to it, never through a link, and must be a plain file of ours with no group or other bits, exactly one key long. Anything else is refused and never replaced | One key's bytes | No: unit-tested rule, and link, mode and length tests |

## Threats (STRIDE-lite)
- **Spoofing:** another user cannot reach the socket in the 0700 folder, and the sender check refuses one that could. A process of the same user can send Show, Quit or Settings, as any program in the session can post the command on Windows.
- **Tampering:** a same-user process can write a false ending mark or id in the lock file, or answer falsely on the socket; the end only hits a process that runs our own program as us and is not this one, as Windows' ending window allows.
- **Logging / repudiation:** only fixed texts and the OS's error reach the log, never a command, a path or an id.
- **Information disclosure:** a wrap key lives on the heap for one call, never in a log, and is wiped as it drops. The spare alone is kept on disk, 0600 in a 0700 folder, for an adapter that asks for it (ADR-0097).
- **Tampering, the spare:** a new one is written whole to a draft, synced and linked to its name, so a stop never leaves half a key, and an existing one is never replaced. Another user who may write in the data folder can only swap in a folder that is not ours, which is refused.
- **Denial of service:** a copy that connects and stays silent or sends slowly costs `read_ms` once per connection, as the word is read against one deadline, and one gone before its accept costs nothing, as the socket never blocks. The socket's thread also waits on a wake pair, so a stop ends it on every system; ending a hanging copy waits a bounded time. A stream that waits for its answer stays open until then or until the socket closes, one for each later copy.
- **Elevation:** `unsafe` blocks, each with its `SAFETY` note: two in `calendar.rs` (`localtime_r` and reading the time it filled) and, on macOS alone, six in `instance/peer/macos.rs` (`getpeereid`, two kernel-queue calls that name no descriptor, `proc_pidpath`, `proc_pidinfo` and reading the struct it filled).
- **macOS reuse of a process id:** between the last check and the kill the process could end and its id be given again; the queue shows an end before the check, so the gap is a few microseconds, and macOS walks through its ids before it reuses one.

### The worker's start (P15, ADR-0085)
- **Spoofing and tampering:** the worker is `keyxtend-worker` in the app's own folder, by its absolute path, never a search path. Whoever can write there can replace the app itself.
- **Information disclosure:** the worker inherits its two pipes and `/dev/null`, and no other file of ours; tests list its open files and its variables.
- **Denial of service:** its memory is capped on Linux, and the host's own time limits end one that hangs; a worker is reaped under a lock, so ending it never reaches a stranger's process.
- **Elevation:** on Linux it can gain no right (`no_new_privs`), checked before its first ask. It still runs as the user, with the user's files and network: no AppContainer-like box exists on every Linux, and Landlock is a later step.
- **`unsafe`:** nine blocks in `worker/start.rs`, each with its `SAFETY` note, all calls to the C library's `posix_spawn` family.

### The word packs (P15, ADR-0032)
- **Tampering:** the packs lie in the app's own folder, or the user's; whoever can write there can change the app or its data. Unix keeps no writer out of a mapped file, so a pack is only ever replaced whole, by a rename.
- **Denial of service:** a pack cut short while it is mapped would end the app at its next read; only a program of the same user could do that.
- **`unsafe`:** five spots in `packs.rs`, each with its `SAFETY` note: the map, its unmap, the read of its bytes, and the two marks that let threads share it.

## Findings
### Must fix (blocks Definition of Done)
None.
### Should fix (tracked issue)
None.
### Accepted (with reason)
- macOS gives the worker neither limit (ADR-0085): it runs as the user's own program, until a signed build can use Apple's sandbox.
- The runtime folder is per user, not per session, so a second graphical session of the same user reaches the first one's copy.
