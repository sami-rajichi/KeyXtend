# 115. The setup helper: a key kept in memory, the PC's own trusted list, one switch

- **Date:** 2026-12-21
- **Status:** Accepted (2026-12-21), from P14 task 14, with the rulings given for the owner. Replaces ADR-0108 decision 5's line "First it deletes what an earlier run or a stop left" with decision 5 here, and adds to the rest of that decision.

## Context

- ADR-0108 has the installer's helper sign the program on each PC, as an administrator. It leaves open where the key and the certificate live, which trusted list they enter, what the certificate may do, how the installer talks to the helper, and how the helper protects itself.
- The probe of 2026-12-21 showed that Windows gives uiAccess to a program whose certificate is in the PC's own trusted list (`LocalMachine\Root`).
- Windows' [administrator protection](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/administrator-protection) runs an elevated program as a hidden account with its own profile, so the person's own lists (`CurrentUser`) are not the ones it sees.
- Windows loads a program's imported libraries before its first line. One that it [looks for](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order) beside the helper would run as an administrator.

## Decision

1. **The key lives only in memory.** It is an RSA key of `[key] bits` (3072) from Microsoft's Software Key Storage Provider, made without a name, so Windows never stores it. It cannot be exported and may only sign. It is tied to the certificate for the one signature, then destroyed, and on every way out.
   - The fallback, a stored machine key deleted on every way out, is not used: Windows signs with the key held in memory, which the tests prove.
2. **Only the PC's own trusted list.** The certificate goes into `LocalMachine\Root` and nowhere else; no list of the person's is touched.
   - Each certificate of ours carries the table's mark as its friendly name. A removal takes only one whose mark and whole profile are ours: our subject, self-signed, only code signing, no authority, only digital signatures.
   - A certificate with our name but other powers, or another mark, stays.
3. **The certificate signs programs only.** Code signing is its only extended use; its basic constraints say it is no authority, and its key usage allows digital signatures alone, both marked critical. It signs with SHA-256.
   - It is valid from 25 years before the run to 100 years after (`years_before`, `years_after`), so it outlasts the PC. The signature has no time stamp, as the helper opens no network.
   - Its subject, mark, lifetime, key size, the file names, the read limit, the switches and the exit codes are in kx-platform-windows' `sign.toml`. Its limits (RSA, SHA-256, code signing only, digital signatures only) are fixed in code on purpose, so an edit of the table can never widen them.
4. **One switch.** `--sign` gives the program beside the helper full powers. `--remove` deletes every certificate of ours and a copy that a stop left. Any other argument, none, or two end with `usage`.
   - Each fault ends with its own code from the table, which the installer maps to its message: 0 done, 2 usage, 3 not an administrator, 4 not in Program Files, 5 no program, 6 program running, 7 program refused, 8 key, 9 trusted list, 10 file, 11 signature, 12 check, 13 a stop.
   - 1 means the helper did not start: its table did not read, or Windows refused to limit its library folders. 101 is Rust's own stop; a stop inside the run is caught first and ends with 13. The table may use neither (`NOT_STARTED`, `RUST_STOP`).
5. **A sign run reads the program first,** where ADR-0108 deleted the leftovers first, so a program that needs an earlier certificate never loses it. A program the switch refuses (ours already switched, signed, damaged or someone else's) changes nothing. Then what an earlier run left goes, and the run makes the key and certificate, trusts the certificate, writes and holds the copy, switches and signs it, destroys the key, checks the copy as Windows does and puts it in place.
   - A failure, or a stop that Rust can catch, destroys the key first, then deletes the copy and this run's certificate, found by its exact bytes, so one whose mark failed goes too.
   - The installed program changes only in the last step, a move of the flushed copy in one step.
6. **A running program is refused** before any change. The helper opens it to write and delete, sharing only reading, which Windows refuses while it runs.
7. **Only in Program Files.** The helper works in its own folder, from the path Windows started it by, with links followed once. That folder must lie below one of Windows' two Program Files folders, wherever Windows keeps them, and every later step uses it.
8. **The helper's own program** asks for an administrator and never for uiAccess. It reads only its folder and its one switch, opens no network, and writes one fixed line per fault, with Windows' code; a stop says nothing more.
   - Its first act limits library loads to System32.
   - Microsoft's C runtime is linked into it, and Windows' own part of it (UCRT) is a system API set. So it imports at start only libraries Windows takes from System32 alone: KnownDLLs, `ntdll` and API sets.
   - It delay-loads the rest (`crypt32`, `ncrypt`, `wintrust`, `mssign32`). The root manifest lists both groups (`[workspace.metadata.stage.windows.setup]`); the helper's build and tests read them, and the stage refuses a helper that imports anything else at start.
9. **On Linux and macOS** the crate builds a program that says it runs only on Windows, as `kx-target-window` does, so the workspace builds and tests there.

## Consequences

- No key is ever written to a disk. A stop that Rust cannot catch, such as a power cut, leaves at most the copy and a trusted certificate, which the next run or a removal takes away; the program still starts.
- Once the run ends, nobody holds the key, so nobody can sign another program with the trusted certificate.
- A removal finds ours by more than its name; a look-alike certificate that someone else made stays.
- The installer (task 15) runs the helper from the installed folder only, brings the unswitched program again before each `--sign`, and runs `--remove` when KeyXtend is removed or installed again the simple way.
- Tests never touch the PC's lists: they use a list in memory and copies of a program in a temporary folder. One run on the owner's PC checks the rest.

## Alternatives

- **A stored machine key, deleted after the run:** a stop could leave it on the disk; not needed.
- **The person's own lists (`CurrentUser`):** administrator protection's hidden account has lists of its own; refused.
- **A time stamp:** it needs the network; refused.
- **Removal by subject alone:** it would take another maker's certificate of the same name; refused.
- **A static C runtime for the whole workspace (`+crt-static`):** it changes every program and its C++ parts; the helper's own link switches do it for the helper alone.
