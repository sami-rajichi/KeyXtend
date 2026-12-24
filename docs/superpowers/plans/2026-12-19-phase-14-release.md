# P14 — The release, version 1.0

## Goal
- KeyXtend 1.0 installs like normal software on Windows and Linux, starts by itself, and is published for free ([design](../specs/2026-12-19-release-design.md), [item](../../items/P14.md)).
- The website and the book have [their own plan](2026-12-19-phase-14-book.md) (part 5).

## Scope
- In: parts 1 to 4 and 6 of the design.
- Out: a bought signature, the Microsoft Store ([F19](../../items/F19.md)), the Mac package and the friend's checklist ([F20](../../items/F20.md)), Scoop, `.rpm`, AppImage, a public Mac download, Windows 10 tests, languages other than EN, FR and AR.

## How the work runs
- One branch, `feat/P14-release`. The owner checks after each part; nothing is pushed or published without a yes.
- Two helpers, three at most, work side by side where the list says **side by side**; each has its own worktree and build folder. Signing, security and installer work runs alone.
- Each download is asked for first, with its name and size.

## Design notes
- **New crates:** `apps/keyxtend-setup` (the installer's helper), `crates/kx-mod-news` (the new-version look).
- **New ports:** `SignIn` (reads and sets the sign-in entry, and says who turned it off), `News` (asks the worker for the newest version), `TaskButton` (a window's own taskbar name and icon).
- **New worker job:** `news`, over the checked HTTPS of `kx-platform-net`, with kx-ipc's `NewsAsk` and `NewsNote`. Tidy F5 keeps it apart like the other jobs.
- **New settings:** `[kernel] sign_in = true`; `[news] look = "ask"` (`on`, `off`), `every_days = 7`; `[ui] software_drawing = false`.
- **New tables:** `[workspace.metadata.dist]` (names, addresses, versions of the tools), `packaging/windows`, `packaging/linux`, `packaging/macos`.
- **New tokens:** the app icon, its small form and its gear form in `icons.toml`, with their colours.
- **New texts:** the sign-in row, the new-version question, banner and switch, the About page, the simple-way banner, the KDE scale notice; each in EN, FR and AR.
- **ADRs:** 0108 one Windows program, always protected, signed on each PC (replaces lines of ADR-0003 and ADR-0030); 0109 how Windows people get it: the website, then winget; 0110 start at sign-in; 0111 the new-version look; 0112 Linux packages; 0113 free to use, not to copy.

## Tasks

### Part 1 — The keyboard itself
1. **The waiting updates in one batch.** Files: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `.github`.
   - Test first: the whole test job is green before and after. Implement: take the four open Dependabot changes; move `age` off the ignored advisory and drop the ignore.
   - Verify: every gate of the Definition of Done passes; `cargo audit` ignores nothing for `age`.
2. **The icon from one drawing** *(side by side with 5)*. Files: `assets/icons/app/*.svg`, `xtask icons`, `icons.toml`.
   - Test first: the made files equal a fresh render, and each size the systems ask for exists. Implement: the full, small (X key only) and gear drawings; `.ico`, `.icns` and Linux sizes made by xtask.
   - Verify: `cargo xtask icons --check`; the owner sees the sizes once.
3. **The icon everywhere.** Files: `apps/keyxtend/build.rs`, the hub's tray and notices, `Bubble.qml`, `SettingsWindow.qml`.
   - Test first: the program holds the icon and the version facts; the tray, bubble and notice name the new drawing in both modes. Verify: Quick tests and `cargo test -p keyxtend`.
4. **Settings as a small program of its own.** Files: `kx-platform` `ui/task.rs`, the three adapters, `SettingsWindow.qml`.
   - Test first: Settings' window carries its own name, group and gear icon; no keyboard window has a taskbar button. Verify: adapter tests, then the owner's eyes on Windows and both Linux desktops.
5. **Start at sign-in.** Files: `kx-platform` `ui/signin.rs`, the adapters, `apps/keyxtend` `args` and `boot`, `kx-kernel/settings-page.toml`.
   - Test first: on by default; off leaves at once when the system starts it; a system-side "off" is shown and never undone; portable is off; a sign-in start shows a hidden keyboard.
   - Verify: tests on the fake platform and each adapter with a stand-in store; a real sign-out with the owner.
6. **The new-version look.** Files: `kx-mod-news` (`kx-new-module`), the worker's `news` job, kx-ipc.
   - Test first: nothing is asked before a yes; a week passes by the injected clock; an older, equal, broken or huge answer shows nothing; a newer one shows one banner whose button opens the fixed address.
   - Verify: module and worker tests against a local server; `cargo tree -p keyxtend` shows no network crate.
7. **About.** Files: `kx-kernel/settings-page.toml`, `SetAbout.qml`. Test first: the version comes from the workspace, and the maker, licence and website rows fit in EN, FR and AR.
8. **Every release build is protected** (ADR-0108). Files: `apps/keyxtend/build/choice.rs`, `run.rs`, `run/given.rs`, `kx-ui` `harden`.
   - Test first: a release program without uiAccess pins its libraries and Qt's folders too; Qt reads only ahead-of-time QML; the stage refuses `.qml`, `.js` and `.mjs`.
9. **Nothing private leaks out of a build.** Files: `.cargo/config.toml`, `kx-platform-windows`, `xtask stage`, `licenses/`.
   - Test first: the staged programs hold no user folder name; crash reports leave our memory out; the Visual C++ runtime is staged; each shipped part has its notice.
   - Verify with the owner's yes: a Process Monitor trace of the signed build, with planted per-user COM classes, fonts and Qt variables.
10. **Small repairs** *(side by side with 9)*. Files: the guards and `spots.rs`, `[ui] software_drawing`, Linux adapter logs, `layouts.rs`, the KDE notice.
    - Test first, one each: a taskbar that grows moves the keyboard; the software choice reaches Qt before it starts; each missing thing is logged once; text typed in Settings uses Settings' layout; a new KDE scale shows one notice.
11. **Memory and the long run:** moved after 1.0 to [F18](../../items/F18.md) (owner, 2026-12-20).
12. **Owner's check 1** with the signed test install: icons, Settings in the taskbar, sign-in start, the question, About, headphones in and out, Arabic (101), Narrator and NVDA.

### Part 2 — Windows (alone, in order)
13. **Probe, thrown away after:** a program that signs itself gets uiAccess, also under Windows' administrator protection. Result goes to the design. *Done 2026-12-21: the design's Part 2 holds the result and three rules for tasks 14 and 15.*
14. **The helper** `keyxtend-setup`. Files: `apps/keyxtend-setup`, `kx-platform-windows` `sign`, `docs/security/keyxtend-setup.md`.
    - Test first: the certificate signs programs only and lasts as set; the key cannot be read and is gone after; a second run replaces the first; removal leaves none; any failure leaves the simple program working.
    - Verify: tests in a store of their own, then one real run with the owner's yes.
15. **The installer.** Files: `packaging/windows/keyxtend.iss` with three text files, `xtask dist windows`, the agreement's draft.
    - Test first: the script's names, version and file list come from the workspace and the stage. Implement: the design's pages; the portable folder.
    - Verify: a CI job installs silently, updates, removes, and finds no file, registry entry or certificate left.
16. **winget's listing files.** Files: `packaging/windows/winget`, `xtask dist winget`. Test first: the version, address and fingerprint come from the workspace and the built installer. Verify: `winget validate`, then a silent install, update and removal from the local files.
17. **The Store:** moved after 1.0 to [F19](../../items/F19.md) (owner, 2026-12-20).
18. **Owner's check 2:** install, both answers to full powers, update, remove.

### Part 3 — Linux
19. **The oldest Linux we can build on.** Files: `.github`, `[workspace.metadata.stage.linux]`. Verify: the stage starts in Debian, Fedora and Arch containers with no library missing.
20. **The `.deb`.** Files: `packaging/linux`, `xtask dist deb`.
    - Test first: its needs come from the stage's table; the menu entry, icons and mouse rule are in place; removal takes them away.
21. **The one command.** Files: `packaging/linux/install.sh`. Test first: a wrong fingerprint stops it; it works without administrator rights; `--remove` leaves only the saved data.
22. **Owner's check 3** on both test PCs: browser download, command, update, remove, icons, Settings in the taskbar, sign-in start.
23. *Moved after 1.0 to [F20](../../items/F20.md) (owner, 2026-12-21).* **The Mac package.** Files: `packaging/macos`, `.github/workflows/mac.yml`. Test first: the bundle has its icon, no Dock icon for the keyboard, its permission texts and one signature on every build. Verify: `tools/mac-live` passes on the packaged app.
    - The signing identity goes into GitHub's secrets only with the owner's yes.
24. *Moved after 1.0 to [F20](../../items/F20.md).* **The friend's checklist:** one page, easy English, 15 things to try, what to send back.

### Part 6 — Publishing (after the book)
25. **Texts.** The agreement, the privacy page, README, `SECURITY.md`, `docs/systems.md`, release notes, the winget listing. No lawyer has read them, and the owner is told.
26. **The release workflow.** Files: `.github/workflows/release.yml`, `xtask sbom`, `docs/security/ci.md`. Test first: a tag that differs from the workspace version stops it. Verify: a trial run on the branch makes every file, its fingerprint and proof of origin, as a draft.
27. **Cloud services' facts** read again on their own pages, with their dates (ADR-0047).
28. **Version 1.0.0**, changelog, `docs/WORKLOG.md`, `FEATURES.md`, `docs/items`; P14's leftover notes move to "after 1.0" with reasons.
29. **Reviews:** `kx-review` on every changed file, `kx-security-check`, `/code-review`, `/security-review`, `kx-module-done` with its evidence.
30. **Publish, one yes each:** push and pull request; merge; tag and draft; release and website; repository description; the winget listing, with one real install by its command afterwards; the announcement's places and words.

## Edge cases
1. Windows is updated or restarted in the middle of an install or an update.
2. An administrator's account approves the install for another person.
3. The certificate, the key or the signature fails, or antivirus removes the helper.
4. A program file is changed after signing: it must not start with full powers, and the person is told.
5. The installed version and a portable folder are started together.
6. The disk is full, or Program Files lies on another drive.
7. An older installer runs over a newer version.
8. The new-version file is missing, huge, not valid, or names an older version; the PC is offline for months; its clock is wrong.
9. The person turned the start off in Windows' Startup page, or GNOME's.
10. KeyXtend is used while it is being removed, so the last clicks still work with Windows' own keyboard.
11. A Linux without `sudo`, without `curl`, or with a processor we do not build for: a plain message.
12. Smart App Control refuses the installer: the website says what the person sees.

## Security
- The helper runs as administrator, reads no input but its own folder and one switch, and opens no network.
- Threats to test: a planted library beside the installer, a swapped program between copy and sign, a key left behind, a certificate with wider powers, a false new-version file.
- The weekly look sends no identifier, version or language; the address is fixed, with no redirect to another host.
- Secrets: only the Mac identity, in GitHub's secret store.

## Manual checks by the owner
- Checks 1, 2 and 3 above, the book's two checks, and one last install from the published files.

## Done when
- The [Definition of Done](../../roadmap.md) holds, every install leaves nothing behind after removal, and the owner installed the published files themself.
