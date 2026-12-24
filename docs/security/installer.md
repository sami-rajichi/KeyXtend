# Security note: the Windows installer

- **Owner:** product owner
- **Last review:** 2026-12-23 (P14, ADR-0118: how a hanging copy is told and ended, from the code); 2026-12-21 (P14 task 15b `kx-security-check`, then its review's fix round)
- **Status:** Reviewed by reading and a test build; the real install, update and removal wait for the owner's yes and
  for the CI job's first run
- **Scope:** `packaging/windows/keyxtend.iss` with `code/*.iss` and `lang/*.isl` (ADR-0116), `cargo xtask dist windows`
  (`xtask/src/dist`), the portable zip, and the CI checks in `packaging/windows/ci`. The helper it runs has its own note
  (`keyxtend-setup.md`).

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| Administrator rights (`PrivilegesRequired=admin`) | A per-PC install in Program Files, the PC's start at sign-in and the helper's trusted list | No install for every person on the PC, and no full powers |
| Run programs as the person who started it (`runasoriginaluser`, `ShellExecAsOriginalUser`) | "Start KeyXtend", a running copy's `--quit` and the agreement's page run as that person, never elevated | The keyboard would start elevated, or as administrator protection's hidden account |
| Read Windows' session record, the PC's profile list and the person's hive at removal | Inno cannot run anything as the person at uninstall (ADR-0116 decision 9) | The data question and the `Run` clean-up would reach the wrong account |
| Delete one folder named `KeyXtend` in the person's own data folder | The person asked for their data to go | Their data stays, which is also the default |
| Open a running copy's mutex for waiting (`OpenMutexW`) | A copy of another account counts as running when its rights refuse us | The installer would not ask to close it, and a removal would end with a restart |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The full powers answer | Public | Inno's own key of this install (`SetPreviousData`) | No | Until removal |
| The person's KeyXtend data | Sensitive (it holds settings, clips and the vault, each as ADR-0010 keeps it) | Never read; only deleted when the person asks | As the app keeps it | Kept by default |
| Inno's log | Public | Only with `/LOG`, where the caller names; it holds file names, never data | No | The caller's |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| Its command line | Only `/FULLPOWERS` is ours, compared whole and in any case; Inno reads its own switches | N/A | No |
| The session's person, from `LogonUI\SessionData\<session>` (`LoggedOnUserSID`) under HKLM, which only Windows writes | Windows does not document it, so no key, no value or a SID without a profile keeps the data and asks nothing | One value | No |
| The person's `LOCALAPPDATA` in their own `Volatile Environment`, which they can write | Only compared: the folder comes from the admin-only profile list plus `AppData\Local`, and must equal it; no `%` or `..` in the profile | One folder | No |
| Each folder from the profile down to `KeyXtend` | None may be a reparse point (junction or link); checked when asking and again just before the delete | Four folders | No |
| The person's `Run` value | Deleted only when it names this install's program | N/A | No |
| The installed program's version (older over newer) | Read by Windows' version call from the install folder Inno recorded; the message names the version Windows' list shows | N/A | No |
| The helper's exit code | Each `sign.toml` code and the helper's own 1 and 101 has a message from the dist table, checked in every language at build time; any other names itself; every failure leaves the simple way | The table's tries and wait (3 × 2 s) | No |
| The program in place before the helper runs | Its SHA-256 must be the one this installer brought, or the helper is skipped and the person told | One file | No |
| The stage, for `dist` | Its own check runs again, its list must hold every file, and the program must carry the workspace's version | The stage's budget | Unit tests of the stamp reader |
| ISCC | Found only through the table's env var and refused unless it says the table's version; CI fetches it by its SHA-256 | N/A | No |

## Threats (STRIDE-lite)
- **Spoofing:** an unsigned download shows Windows' blue warning, told openly (design Part 2). The person at removal is
  the account Windows records as signed in to this session, which no user can write; a key a user plants in their own
  hive names nobody.
- **Tampering:**
  - *A person's planted data path:* a standard user can write their own `LOCALAPPDATA` value; the uninstaller only
    compares it with the folder the admin-only profile list gives, and asks nothing when they differ.
  - *A link on the way:* a junction or link anywhere from the profile folder down to `KeyXtend` keeps the data. The
    check runs when asking and again right before the delete, which acts only on the folder the question showed;
    `DelTree` also removes a link inside the folder without entering it.
  - *An empty or changed path:* the delete needs the person's Delete answer, a folder that still exists and checks the
    same; the data stays when the uninstaller starts or anything fails.
  - *A changed program or helper:* both lie in Program Files, which only an administrator can change; Inno writes no
    `Permissions:`, so its rights stay Windows' own.
- **Logging / repudiation:** the installer writes no log of its own; Inno's optional log names files, never the
  person's data.
- **Information disclosure:** nothing is sent anywhere. The agreement's button opens the project's page at the release
  tag, compiled in, only when clicked.
- **Denial of service:** the helper's retries are bounded by the table. A copy that hangs is
  ended by `--quit` itself when the installed version knows ADR-0118. One that still runs after two `--quit` calls is
  left to Windows' Restart Manager, which asks; a file still in use at removal goes at the next restart. No file is
  replaced at a restart during an install, but Inno does not restore replaced files after a stop or a power cut, so an
  update stopped while copying leaves old and new files mixed until the installer runs again.
- **Elevation:**
  - The keyboard is never started elevated: "Start KeyXtend", a silent update's restart and the install's `--quit` run
    as the person. Only the uninstaller's `--quit` runs elevated, as Inno has no other way then; it starts the installed
    program from Program Files, which reaches a running copy or ends at once, and probes and writes no data folder.
  - Under administrator protection, or when another person's administrator approves, the uninstaller is another
    account: it counts the copy as running from the mutex's refused rights, but its `--quit` may not reach the copy.
    The copy then keeps running, the files it holds go at the next restart, and the removal asks for one; `--remove`
    still takes the certificate away.
  - The helper runs elevated, hidden, from the install folder only after the files are in place (`keyxtend-setup.md`).
  - The portable zip holds no helper, so nothing in it asks for elevation.

## Findings
### Must fix (blocks Definition of Done)
- None open.
### Should fix (tracked issue)
- **The first CI run** of `installer.yml` must pass before the release; it could not run before the push.
### Accepted (with reason)
- **No installer signature:** no certificate is bought (design Part 2); the blue warning is told openly.
- **The person's data stays when Windows' session record is missing or does not agree** (no record, no profile, a
  `LOCALAPPDATA` elsewhere, or a link on the way), and nothing is asked; keeping is the safe side. Windows does not
  document that record, so a later Windows that drops it only means the data stays.
- **A program in place that is not this installer's** (a file in use kept the old one after Ignore): the helper is
  skipped, so an older signed program keeps its certificate, and the person is asked to restart and run the installer
  again.
- **The uninstaller's `--quit` runs elevated:** Inno cannot run as the person at uninstall; the program it starts is
  ours, from Program Files.
- **A swap between the last link check and `DelTree`:** it needs a rename of the person's `AppData\Local` (or
  `AppData`) into a link in that instant, which Windows refuses while files in it are open, as they are for a signed-in
  person; a link put at `KeyXtend` itself is only removed.
