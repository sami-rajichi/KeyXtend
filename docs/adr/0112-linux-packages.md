# 112. Linux packages: built on the oldest Linux they start on

- **Date:** 2026-12-22
- **Status:** Accepted (2026-12-22), with the release design and P14's tasks 19 (the base), 20 (the `.deb`) and 21 (the one command).

## Context

- A Linux program asks the system for versions of the C and C++ libraries, and gets the versions of the Linux it was built on. Built on Ubuntu 24.04, KeyXtend asked for glibc 2.39, so Ubuntu 22.04, Debian 12 and Mint 21 could not start it.
- Qt 6.11.2's own files ask for glibc 2.34 and libstdc++ 3.4.29. The limit was our build's, not Qt's.
- Debian, Fedora and Arch name their packages in their own ways, and their desktops bring different libraries.
- GitHub takes its older build machines away after a few years.

## Decision

1. **The base is Ubuntu 22.04** (glibc 2.35, libstdc++ 3.4.30). It opens Ubuntu 22.04 and later, Debian 12 and later, and today's Fedora and Arch. Mint 21 is made from Ubuntu 22.04, so it is expected to work, but it was not tried.
2. **The stage refuses a newer build.** The stage table's `base` names the system and the newest version of each family it has (`GLIBC`, `GLIBCXX`, `CXXABI`, `GCC`). The check reads the versions every staged file asks for, and a refusal names the file, the version and the system to build on. It also refuses a file that names a table twice, or whose version table goes over its records again, as no linker writes one.
   - A version named by a word instead of a number passes only when `base` lists it: the two Ubuntu 22.04's C++ library offers, `CXXABI_FLOAT128` and `CXXABI_TM_1`. `GLIBC_PRIVATE` is there too, but the C library keeps it for its own parts, so the refusal says "does not offer programs".
   - A version the loader goes on without (a weak one) does not count, here or in the start check.
   - Other libraries' versions are not judged there; the start check finds a missing one.
3. **CI builds the stage in an Ubuntu 22.04 container,** pinned by its digest, so it outlives GitHub's machine of that age. The tests stay on GitHub's newest Ubuntu.
4. **One script proves the start,** `packaging/linux/ci/start.sh`, the same by hand and in CI's Debian 12, Fedora 43 and Arch containers. No staged file may lack a library or a version. The program must show its window on an unseen screen, keep it for a few seconds, as what differs between distributions may fail late, and end by `--quit`. Its log, which the check always prints, may hold no error and no module that failed.
5. **The library table names packages.** Each system library of the stage has its Debian packages, newest name first, for the `.deb`'s Depends line. On Debian and Ubuntu the start check installs exactly those, not a desktop, and each must hold its library. So it proves the `.deb`'s list there, not what a desktop has.
6. **On Fedora and Arch the check installs GNOME, then the one library it lacks and we do not ship,** and says which that is: `libxkbcommon-x11`, on Fedora alone. For Ubuntu and Debian the table below has the answer.
7. **X11's six helper libraries ship beside Qt,** in the `.deb` and in the folder: `libxcb-cursor`, `-icccm`, `-image`, `-keysyms`, `-render-util` and `-util`. They come from Ubuntu 22.04's packages, each held to its reviewed SHA-256, and add 40 KB to a download.
   - `libxkbcommon-x11` stays the system's: it fills in the private parts of `libxkbcommon`'s own structures, so the two must be of one version.

## What GNOME lacks

Measured on 2026-12-22 from each distribution's own package lists, before we shipped the helper libraries. KDE lacks nothing anywhere.

| System | What its GNOME does not bring |
|---|---|
| Ubuntu 22.04 and 24.04, Debian 12 and 13 | `libxcb-cursor0` |
| Fedora 43, Workstation as installed from its image | nothing |
| Fedora 43, `gnome-shell` alone | `xcb-util-cursor`, `xcb-util-wm`, `xcb-util-image`, `xcb-util-keysyms`, `xcb-util-renderutil`, `libxkbcommon-x11` |
| Arch | `xcb-util-cursor`, `xcb-util-wm`, `xcb-util-image`, `xcb-util-keysyms`, `xcb-util-renderutil` |

Xfce on Ubuntu and Debian and Cinnamon on Debian lack one to seven of the same family. We ship all of it but `libxkbcommon-x11`: the `.deb` asks for that one, and the one command names it where it is missing.

## The `.deb`

`cargo xtask dist deb` packs the checked stage for Ubuntu and Debian; Mint takes Ubuntu's packages, but was not tried. Every file, field and script is made and tested on any system; only the last step calls `dpkg-deb`, on Linux.

1. **Places.** The stage lies in `/opt/keyxtend`, `/usr/bin/keyxtend` is a link to the program, and the menu entries, the icons, the mouse rule and the software centres' texts lie where every desktop looks. Nothing goes into a home folder, ever.
2. **Needs.** The Depends line is the stage's own package table, and the C library's package is asked for in the base's version, so an older system refuses the package before it changes anything.
3. **The mouse rule comes with it** (ADR-0100), as the package manager already asked for the password. The install has udev apply it at once, and the app takes the rule from the package's folder too, so its own password window never opens.
   - The step first loads `uinput`, which Debian builds as a module that nothing loads, so udev has a device to give rights on.
   - It asks udev for mice and `uinput` alone, by a `bind` event. A `change` event made X.org take each mouse away and add it again: on Ubuntu 24.04 an update ended a drag under way, and Grab moved no window until KeyXtend started again.
   - A removal takes the rights back from the devices the rule marked, unless another rule still gives them. udev gives a device its old rights once more at the first event after the rule went, so the script asks it first and takes them last.
   - Ubuntu 22.04's udev gives them at every later event too, so there they may come back until the next restart when something asks it about those devices again. On Ubuntu a sign-in before the next restart may also give `/dev/uinput` back, never a mouse.
   - It needs `setfacl`, which Ubuntu's and Debian's own desktop tasks bring; without it the rights go at the next restart.
4. **Everyone's start at sign-in** (ADR-0110) is a link in `/etc/xdg/autostart` to a file in the package's folder. A plain file there counts as the administrator's settings, which a removal leaves behind; the link goes. An administrator who deletes the link gets it back with the next update: the switch in Settings and the desktop's own page are each person's way to turn it off.
5. **Every entry names its program** (`TryExec`), the package's and the one a person's own switch writes, so after a removal every desktop skips it and shows no error.
6. **An update leaves a running copy running,** as nothing may take away a person's only keyboard, and KeyXtend never starts itself. The next start is the new version.
   - A copy that sticks after Quit is still ended by the next start, though its program's file is gone (`kx-platform-unix`).
   - The old copy has its program and libraries in memory. What it opens later is the new version's: a worker of another protocol is refused by its first frame, and a word pack or library that does not fit fails as a missing one does. So a feature may stop until the next start, never the typing.
7. **A removal ends each running copy last,** after the package's files went, with the signal a sign-out sends. It ends only programs whose file is gone, so never another program in that folder. A container's own KeyXtend looks the same only after an update inside that container; it would be ended too. It also gives back an empty `/opt`, which `dpkg` takes with the last package in it.
8. **Versions.** `X.Y.Z-word` becomes `X.Y.Z~word`, which Debian sorts before its release. The file keeps the workspace's own version in its name.
9. **The same input gives the same bytes:** every file takes the time of the commit it is built from. Another `dpkg` may press the files differently, so this holds on the base system.
10. **Each program tells its version** as plain text in its file, as an ELF file has no version facts, so a stage of another version is refused.
11. **One script proves it,** `packaging/linux/ci/deb.sh`, by hand and in CI: the install, the start from `/opt/keyxtend`, an update under a running copy that then opens its Settings and quits for the new version, and a removal after which no file of ours is left. It fails where root cannot see another account's program, so CI's containers get that right (`SYS_PTRACE`). No container has a running udev, so the mouse rule was tried by hand in virtual PCs: Ubuntu 24.04's desktop, and small Ubuntu 22.04 and Debian 13 systems without one.

`/opt` is where a package from outside a distribution belongs; Debian's own checker, `lintian`, reports it as an error, as it judges packages for Debian itself.

## The one command

The website shows one line to copy. It brings a script that installs KeyXtend on any Linux of the base or newer, updates it when run again, and removes it with `--remove`. `cargo xtask dist linux` makes all it needs from one checked stage: the `.deb`, the folder's archive (`tar.xz`) and the script, filled in from the tables.

1. **The script holds each file's SHA-256.** The website serves the script and the release serves the files, so a file swapped in one place is caught by a value from the other. It never fetches a list of sums, it takes HTTPS only, also after a redirect, and its addresses are fixed in it.
2. **Half a script does nothing:** it is all functions, and its last command calls the first one.
   - **The website's line** is `sh -c '…'`, so every shell reads it alike, fish too. Neither curl nor wget follows a redirect there, as the script is the one file without a sum. What is no script from its first sign to its last line (`# end`) is told in one sentence of the page's language, and nothing runs.
3. **The package where it fits, else the person's own folder.** Where apt keeps the system and `sudo` is there, it installs the `.deb` with `apt-get`. Everywhere else, after a refused password, or with `--folder`, KeyXtend goes into the home, with no administrator.
   - It asks no question of its own; `sudo` asks for the password itself. A sentence before that tells a person without a keyboard to open the desktop's own first.
   - Where there is no `sudo`, an installed package is updated and removed by root, and the script says how. Started through `sudo` it stops at once, as the home would be root's.
   - On a system that apt does not keep (Fedora also offers `apt`), the C library is no package of `dpkg`, so the folder is taken.
4. **The folder** is `~/.local/opt/keyxtend`, with the command in `~/.local/bin`, and the menu entries and icons in the person's data folder. The entries name the program by its whole path, written as the app writes its own.
5. **Never two copies.** With the package there, the folder way refuses. The package way takes an older folder copy away once the package is in, not before: a wrong password must not leave a person without a keyboard.
6. **At every moment a whole copy stands in its place, or the script alone can put it back,** without the network. Nothing deletes the last whole copy.
   - An update unpacks the new copy beside the old one, in the hidden work folder `~/.local/opt/.keyxtend`, and gives each old file a second name there. It waits until the disk has both (`sync`), then deletes the old files where they lie and moves the new copy in. The menu comes after that.
   - The old files are not moved aside, so a running copy goes on and shows by its own path: the next start knows a stuck one by it. Only what cannot be deleted moves into the work folder, such as the `.nfs…` file that a home on the network keeps for a running program; a later run clears it.
   - After a stop at any point the next run, a removal too, first puts the old copy back or ends the swap; the script that lies in that copy does it too. If even that fails, the script keeps the old copy and says where it is.
   - **One run works at a time.** The work folder is the lock: it appears by a rename with its run's name in it, the process and when that started. A run that has ended gives way by a rename of that name, and who took it looks once more for others: of two that come at once one works at most, and both may give way. Two PCs that share one home are not told apart.
7. **A removal ends the running copy last,** after `sudo` had its password, as it may be typed with it. Only the person's data stay, and the last sentence says where.
   - A mouse rule that the app's own setup wrote goes by the same step as the package's (item 3 above), or the script prints the one command for it.
   - Each small step may fail alone. Once the copies have ended, what is still there is tried again for `hold_s` seconds, and the last sentence names what stays.
   - The folder keeps a copy of the script, so this needs no network. That copy cannot install, as no file can hold the sum of the archive it lies in.
8. **The app adds the start at sign-in** at its first start ever in such a folder, as on macOS (ADR-0110), since no package brings one. It knows the folder by the script in it.
9. **It says each step in one sentence,** in English, French or Arabic by the system's language. A path, a command or a word to type has its own line, as an Arabic line would show `--folder` as `folder--`. It never starts KeyXtend: the last sentence says to open it from the applications menu. Each reason to stop has a sentence and a code of its own.

| Code | The script stopped because |
|---|---|
| 1 | A step failed; a whole copy stands, or its place is told |
| 2, 3 | A word it does not know; the kept copy was asked to install |
| 10, 11 | Another processor; a glibc older than the base, or none |
| 12, 13, 14 | No wget, and no curl but a snap's, which may not write there; no `tar` or `xz`; no `sha256sum` |
| 15, 16 | Too little free space; started through `sudo`, or the folder way as root |
| 17, 18, 19 | `--folder` with the package there; nothing is there to remove; a newer version is there |
| 20, 21 | The download did not finish; its file is not the published one |
| 22, 23 | The system did not finish its part, or only an administrator can; no usable home folder |
| 24, 25 | Another run is at work; a removal could not delete everything, or a folder it needs cannot be written |

A test lets the n-th call of every program the script uses fail, end late, or end the whole run, for every n, at an install, an update, a change to the package and a removal, and looks at what is left and what was said. `packaging/linux/ci/command.sh` proves the rest by hand and in CI's Debian 12, Fedora 43 and Arch containers, over real HTTPS from the same machine.

## Consequences

- A stage built on a newer Linux fails with a sentence that says what to do, so no release can leave the base by accident.
- Ubuntu 22.04's compiler and CMake build everything we ship today. A part that asks for newer ones ends this base.
- The start check draws without a graphics card and without a desktop, on X11. Only Ubuntu's GNOME and KDE are tested by hand.
- Moving the base means its name and versions in the stage table, and the image in `ci.yml`.

- After an update, a person who never signs out keeps the old version until they start KeyXtend again.
- Neither a `.deb` nor the folder has a repository behind it in 1.0, so a new version is a new download, or the same command again. The look for new versions tells of it (ADR-0111).
- Someone who removes KeyXtend, keeps their data and installs it in their folder again has no start at sign-in until they turn it on in Settings, as their settings say that they were asked before.

## Alternatives

- **Ask Fedora's or Arch's package manager for the helper libraries:** it needs a password and one list of names per distribution, for 134 KB of files; refused.
- **Ask "for everyone, or for you?":** one more thing to type for a person without a keyboard; `--folder` is there for the few who want it.
- **Restart a running copy after an update:** the package manager runs as the administrator and cannot start a program in a person's session safely, and the keyboard would vanish while they type; refused.
- **The start at sign-in as a settings file of the package (`conffile`):** it would stay after a removal, and only `apt purge` takes it; refused.

- **Debian 11 or Ubuntu 20.04 as the base:** Qt 6.11 itself does not start there; refused.
- **Build on 24.04 and ship our own C library:** it must match the system's graphics driver, which it does not; refused.
- **GitHub's own 22.04 machine:** simpler, but it goes away; refused.
