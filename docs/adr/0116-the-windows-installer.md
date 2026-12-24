# 116. The Windows installer: its pages, the silent default, one switch, and what a removal takes

- **Date:** 2026-12-21
- **Status:** Accepted (2026-12-21), from P14 task 15b, with the rulings given for the owner. Builds on ADR-0012 (Inno
  Setup), ADR-0108 and ADR-0115 (the setup helper) and ADR-0110 (the start at sign-in); edits none of them.

## Context

- ADR-0012 chose Inno Setup for the Windows installer. The release design (Part 2) lists its pages, the full powers
  choice, the silent default, the update and the removal, but not how each is built.
- Windows' administrator protection runs an elevated installer as a hidden account with its own profile and `HKCU`.
  Inno can run a program as the person who started the installer (`runasoriginaluser`, `ExecAsOriginalUser`,
  `ShellExecAsOriginalUser`), but its help says none of these works at uninstall time.
- A program with uiAccess must start through the shell; a plain `CreateProcess` of it is refused.

## Decision

1. **One source for every name.** `cargo xtask dist windows` reads every name and value from its table
   (`[workspace.metadata.dist]`), the workspace, the adapters' tables (`signin.toml`, `sign.toml`, `names.rs`), kx-ui's
   texts and the news page, and hands them to `packaging/windows/keyxtend.iss` as defines in a made file that ISCC takes
   in first. It refuses version 0.0.0, a stage that fails its own check, a program stamped with another version, and an
   ISCC that is not the table's version, found only through the env var the table names.
2. **Pages.** Language, welcome, the agreement (with a button that opens its page at the release's tag in the browser),
   the start at sign-in (ticked), full powers, install, done with "Start KeyXtend". The Ready page is left out, so the
   full powers page's button says Install. The full powers page has two answers, neither ticked, and its button waits
   for one. The install folder is fixed, as uiAccess needs Program Files, so that page ends with one line naming it as
   Windows resolves it and the room it needs, which `xtask dist windows` measures on the stage. Only left clicks are
   needed, and only the agreement scrolls. For one finger, the wizard takes the table's size, and Back, Next, Cancel,
   every list's rows and every pair of choices are at least the table's size (44 pixels high at 100 %).
3. **Without questions.** `/SILENT` and `/VERYSILENT` take full powers with the table's switch (`/FULLPOWERS`); without
   it they keep the last install's answer, and a first install goes the simple way. So a silent update, as winget runs
   it, never drops nor adds full powers on its own. A silent run skips the full powers page, as Inno ends a silent run
   whose Next is off. With `/SUPPRESSMSGBOXES` a running copy is closed and a removal keeps the data; a very silent
   removal without `/NORESTART` restarts the PC by itself when a file was still in use, as Inno does.
4. **The helper.** Once the files are in place and no copy runs, the installer runs the helper hidden from the install
   folder: `--sign` for full powers, `--remove` for the simple way, as the files have just put an unswitched program in
   place. "In use" is tried again as often and as far apart as the table says. Every code of `sign.toml` and the
   helper's own 1 and 101 has a define and a message from the table's `reasons`, shared by kind, and the build refuses
   a language that lacks one; any other code names itself. Every failure leaves the simple way and says what to do.
   Before either switch, the program in place must have the SHA-256 of the one this installer brought; when a file in
   use kept an older one, the helper is skipped and the person told.
5. **A running copy.** Before the files change, the installer asks, then ends the copy with the installed program's
   `--quit`, twice, through the shell and as the person; a copy it cannot reach is left to Windows' Restart Manager,
   which asks too. A silent update starts the program again if it was running. A copy counts as running when its mutex
   exists, also when its rights keep the installer's account out. `--quit` probes and writes no data folder.
6. **Files.** Every file is replaced whatever its version, and one in use at removal goes at the next restart. No
   file is replaced at a restart during an install. Inno does not restore replaced files after a stop or a power cut,
   so an update stopped while copying leaves old and new files mixed until the installer runs again; the helper runs
   only once every file is in place. No `Permissions:` entry changes Program Files' rights, which the helper relies on.
7. **An older version over a newer one** is refused, by the installed program's version numbers, with a message that
   names the installed version as Windows' list of programs shows it.
8. **Removal.** Before the files go, it asks whether to keep or delete the person's data (keep is the default and the
   silent answer), ends a running copy and runs `--remove`. Afterwards it deletes that data if asked, the person's own
   `Run` value only when it names this install's program, its Startup page mark, and the PC's mark. The last message
   says other people's data stays.
9. **The person at removal.** As Inno cannot run anything as the person at uninstall, the uninstaller reads Windows'
   own record of this session's signed-in person (`LogonUI\SessionData\<session>`, value `LoggedOnUserSID`), which
   only Windows writes. Their data folder is the admin-only profile list's folder plus `AppData\Local\KeyXtend`, used
   only when the person's own `LOCALAPPDATA` names the same place and no folder from the profile down is a link. The
   delete acts on the folder the question showed, after the same check again. Windows does not document that record, so
   no record, a mismatch or a link keeps the data and asks nothing. Under administrator protection, or when another
   person's administrator approves, the uninstaller's `--quit` may not reach the person's copy: it then keeps running,
   its files go at the next restart and the removal asks for one.
10. **The portable folder** is a zip of the stage without the helper, with an empty `data` folder and the agreement's
    texts among the notices. The installer installs the same notices, with Inno Setup's licence for its uninstaller.
11. **CI** builds two test versions on a clean runner, installs the first, updates to the second and removes it, the
    simple way and with full powers, and checks that nothing of ours is left (`packaging/windows/ci`).

## Consequences

- Changing a name or a value means one edit in its table; the installer, its tests and the CI check follow.
- A silent install without the switch never adds a certificate, and a silent update keeps the person's answer.
- At removal under administrator protection, the data question and the `Run` clean-up reach the signed-in person, not
  the hidden account; when Windows' record or the folder check fails, the data stays and nothing is asked.
- There is no silent way back from full powers to the simple way (no `/SIMPLE`): an administrator runs the installer
  with its pages, or removes KeyXtend and installs it again without the switch.
- The agreement's button opens the file at the release's tag, so a test build opens a page that does not exist yet.
- The installer needs Inno Setup 7.1.1, whose makers ask commercial users to buy a licence key; KeyXtend is free.

## Alternatives

- **A silent install always the simple way, as the design's line reads:** a winget update would quietly drop full
  powers; refused for the last install's answer.
- **The person's data through `{localappdata}` at uninstall:** under administrator protection it names the hidden
  account's folder; refused.
- **The person from the hive that holds this session's `Volatile Environment` key:** any user can plant such a key
  and their own `LOCALAPPDATA`; refused for Windows' own record.
- **Running `--quit` with `Exec`:** refused, as a program with uiAccess must start through the shell.
- **A Ready page:** one more click that repeats the full powers answer; left out.
