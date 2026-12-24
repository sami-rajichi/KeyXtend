# KeyXtend 1.0 — release design (P14)

- **Date:** 2026-12-19
- **Status:** approved by the owner, 2026-12-19; on 2026-12-20 the owner moved the memory and long-run tests after 1.0 and added the video
- **Item:** [P14](../../items/P14.md); roadmap [Phase 14](../../roadmap.md)

## Intent

- Anyone can find KeyXtend, install it like normal software, and learn it alone, for free.
- It must feel official and never frighten a beginner. Every warning, limit and known problem is told openly, in easy words.
- Publishing costs nothing, and the maker is named.

## Goals

1. Install with left clicks only on Windows and on Ubuntu's family; one command on any other Linux.
2. The keyboard shows by itself when the computer starts, unless the person turns that off.
3. A beginner learns each feature from the book without help, in English, French or Arabic.
4. People hear about a new version without KeyXtend watching them.
5. macOS is not offered in 1.0. Its package and a friend's test on a real Mac come after publishing, as 1.0.1 ([F20](../../items/F20.md), owner, 2026-12-21).
6. A tag builds every file the same way each time, with checksums and proof of origin.

## Not goals

- No bought certificate, domain or service. No telemetry, no automatic program download.
- No Fedora package, AppImage or Flatpak; no graphics-card voice on Linux; no public Mac download.
- No taskbar button for the keyboard: it lives in the tray and the Start menu. Settings has one.

## What would make it a failure

- A warning the website did not mention.
- An install that leaves something behind after it is removed, above all the signature of part 2.
- A book that scrolls, needs dragging, or shows a picture that is not the real app.

## Decisions by the owner (2026-12-19)

| Subject | Decision |
|---|---|
| Price and licence | Free for everyone. The code stays public to read, not to copy (ADR-0030). Opening it later stays possible |
| Windows | The full version, from the website. winget follows right after the release, and the Microsoft Store later ([F19](../../items/F19.md), owner, 2026-12-20) |
| Signature | None bought. The full version signs itself on each PC, after a clear yes |
| Installer | Inno Setup with our icon, colours and texts (ADR-0012) |
| Linux | A `.deb`, and one terminal command for every Linux |
| Icon | Two keycaps: a grey K behind, a blue X in front (`design/icon.html`, number 4) |
| Start | On at sign-in by default, with a switch; the keyboard is in the tray only |
| Settings | Like a small program of its own: in the taskbar on every system, with the K and X icon and a small gear on it |
| Systems | Windows 11, the only Windows it is tested on; Linux. The Mac comes after 1.0 ([F20](../../items/F20.md)) |
| New versions | Asked once; with a yes, a weekly look and a banner |
| Website | One free GitHub page, one HTML file, no scrolling |
| Book | Like a real paper book: realistic, animated, professional, in three languages with real screenshots |
| Video | A short animated film for social media, which leads to the website; tool and voice are chosen together later |
| Maker | Sami Rajichi, with the GitHub page `sami-rajichi`, beside the product's name |
| Contact | The GitHub page and its issues; no email is published |
| Support | Not in 1.0; the page keeps a place for a support key |
| Order | Six parts, each with a short check by the owner |

## Approaches considered

**The trusted Windows install.**

- *The website and own signature (chosen).* The full version has every power and one warning. winget, Windows' own installer by command, is free and marks a listed program as trusted, so it adds an install without that warning.
- *The Microsoft Store as well (first choice, moved to after 1.0 by the owner, 2026-12-20).* It signs for free and never warns, but its version probably lacks uiAccess, and publishing would wait for Microsoft's checks.
- *SignPath Foundation.* Free, but only for open source that is already released and known; small projects were refused in 2026. It stays an idea for later.
- *A bought certificate.* Works at once, but costs money every year, and a new one still starts with no reputation.

**The book.**

- *Our own paper in CSS 3D (chosen).* Pages at rest are live HTML, so the text is sharp, the demonstrations work and a screen reader reads them. Only a turning leaf is cut in narrow strips that bend like paper.
- *A page-flip library.* Faster to start, but it draws pages as pictures or stiff boards, and it is one more licence.
- *A 3D scene in WebGL.* The most realistic paper, but the text blurs, and weak laptops and screen readers suffer.

**One Windows program or two builds.**

- *One program (chosen).* It is built without uiAccess; the installer's helper switches uiAccess on and signs. The portable folder, the full version and a later Store version then run the same tested program. Today only the uiAccess build limits where libraries load from, so every release build takes those protections first; a new ADR replaces that line of ADR-0003 and the signing routes of ADR-0030.
- *Two builds.* Simple to read, but everything is built, staged and tested twice.

## Part 1 — The keyboard itself

- **Icon.** One SVG is the source. The build makes every size from it: the `.ico` in the program, the tray, the bubble, the notices, Settings' window, the Linux icon folders and the Mac `.icns`. Below 24 px a simpler drawing with only the X key is used.
- **Settings in the taskbar.** Its window has a taskbar or dock button on every system, under its own name and icon: the two keycaps with a small gear in a corner. The keyboard's own windows stay out of the taskbar.
- **Start at sign-in.** A new port `SignIn` reads and sets the system's own entry; a setting in Features and system shows it, on by default.
  - Windows full version: the installer writes one entry for the whole PC, and each person's own setting decides whether KeyXtend stays or leaves at once. So it works when another person's administrator account approved the install. If someone turned it off in Windows' own Startup page, KeyXtend shows it as off and never turns it back on.
  - Portable folder: off by default, as a USB stick leaves nothing behind (ADR-0015).
  - Linux: a desktop entry in the autostart folder. macOS: the login item.
  - A start at sign-in always shows the keyboard, also when it was hidden before.
  - It cannot show on Windows' sign-in screen. The book says how to use Windows' own keyboard there.
- **New versions.** At the first start a banner asks if KeyXtend may look for a new version once a week.
  - With a yes, the worker reads one small file from our GitHub page, with a fixed address. It downloads no program.
  - A newer version shows a banner whose button opens the download page in the browser.
  - The question says that GitHub sees the internet address, as with any web page.
  - Settings has the switch and a "Look now" button.
- **About.** A row in Settings with the version, the maker, the licence and the website.
- **Ready for other people's PCs.** The checks P14's notes ask for before any build leaves this PC:
  - the Visual C++ runtime ships beside the program; no per-user COM class, font, QML cache or planted Qt variable loads into the uiAccess program; a crash report holds no typed text; no build path names the builder;
  - every bundled part's notice is in `licenses/`; `age` moves to a fixed release; the waiting dependency updates are merged in one batch;
  - the keyboard is placed again when only the taskbar changes size; a software-drawing choice helps weak PCs; Linux says each missing thing once in its log;
  - text typed in Settings takes Settings' own layout; Arabic (101) is type-tested; sounds are checked while headphones are plugged and unplugged;
  - Narrator and NVDA read the keyboard and Settings.
- **Memory and speed come after 1.0** ([F18](../../items/F18.md)), with the long run of gate G14. The known issues in the book say openly that no run of many hours was measured yet.
- Other languages' dead keys, two-screen checks, the worker's sandbox, a faster start and the backup question at first start move to "after 1.0" in P14's file, each with its reason.
- **Windows 11 is what 1.0 promises.** It was built and tested only there. It may start on Windows 10, and the website says nobody has tested that.

## Part 2 — Windows

- **A probe comes first.** On this PC: a program that signs itself and gets uiAccess.
  - Result (2026-12-21): a certificate made on this PC, for signing programs only and in the PC's trusted list, gives uiAccess to the program it signed; the development certificate showed it on the owner's PC.
  - Windows' administrator protection runs each elevated program as a hidden administrator account with its own profile and its own `HKCU`. So the helper keeps its key and certificate in the PC's own stores, never a user's; the installer starts KeyXtend at the end, and deletes saved data at removal, as the person who installed it.
  - The protection is off by default and asks for Windows Hello at each elevation, so it was not tried on this PC; beta testers who use it check one install.
- **Full version** (`KeyXtend-Setup-1.0.0.exe`). Inno Setup, per PC, in Program Files, in English, French and Arabic.
  - Pages: language, welcome, the agreement, start at sign-in (ticked), full powers, install, done with "Start KeyXtend". Big buttons; no page scrolls except the agreement, which also opens in the browser.
  - Full powers has a page of its own with nothing ticked: *Yes, full powers* or *No, the simple way*, and one sentence on what a yes adds to this PC.
  - An install without questions (`/SILENT`, winget) goes the simple way unless a switch asks for full powers. Scoop is dropped.
  - On a Windows "N" edition it says that video needs Microsoft's free Media Feature Pack.
  - It closes a running KeyXtend, asks before that, keeps settings on an update, and removes everything it added.
  - Removing it asks whether to keep or delete the saved data of the person removing it; keep is the default. Other people's data on that PC stays, and the last page says so.
- **The own signature** (a small helper, run only by the installer, as administrator).
  - It makes a new key on that PC, a certificate that may only sign programs, named "KeyXtend on this PC", and adds that certificate to the PC's trusted list.
  - It switches uiAccess on in a copy of the program, signs the copy, destroys the key and checks the signature. Only then does the copy take the program's place, so a stop at any moment leaves a keyboard that starts (ADR-0108). Nobody can sign anything else with that key later, us included.
  - An update makes a new certificate and removes the old one. Removing KeyXtend removes it too.
  - If any step fails, or the person unticks it, the program is installed without uiAccess and still works; a banner says what is missing and how to add it.
  - AutoHotkey's installer works the same way ([its manual](https://www.autohotkey.com/docs/v2/Program.htm)); ours also destroys the key. A new ADR and `docs/security/keyxtend-setup.md` record the threats.
- **winget.** The release makes the listing's files. After the release is up, and with the owner's yes, they go to Microsoft's public winget list. Microsoft tests each program there, and its pages name no signature or identity check as a condition. The website shows the command beside the download, with a Copy key.
  - winget marks a program from its own list as trusted, so Windows' blue warning should stay away. That is read in its public source, so one real install proves it before the website says it.
- **Told openly.** The download shows Windows' blue warning once per version, until enough people have installed that very file; each new version starts again, so versions stay few. The simple way cannot stay above the Start menu or type in administrator windows. Smart App Control may refuse the installer, with no way to allow one program.

## Part 3 — Linux

- **`.deb`** for Ubuntu, Debian and Mint, opened by a left click on the download. It holds the stage under `/opt/keyxtend`, a menu entry, the icons and the mouse rule (ADR-0100), so the separate password question goes away.
- **One command** on the website, with a Copy key beside it. The script uses the `.deb` where it fits; elsewhere it unpacks into the user's own folder. It checks the file's fingerprint, says each step, and can remove everything again.
- The build runs on the oldest Linux that Qt 6.11 and our parts allow, so more systems can start it. CI checks in Debian, Fedora and Arch containers that no library is missing; only Ubuntu's GNOME and KDE are tested by hand, and the book says so.
- On KDE, a changed screen scale shows a notice that KeyXtend takes it at its next start, with a Quit button. KeyXtend never starts itself (ARCHITECTURE invariant 14).

## Part 4 — Mac package for one friend (moved after 1.0, [F20](../../items/F20.md))

The owner moved this part after publishing (2026-12-21), so 1.0 waits for nobody; F20 builds it from these lines.

- GitHub's Mac builds `KeyXtend.app` with its icon, no Dock icon and the texts for its permissions, in a disk image. One identity of our own making signs every build, so saved data still opens after an update (ADR-0087); Apple does not know it, so its warning shows.
- It runs on Macs with Apple's own chip (M1 and later). An Intel Mac needs a build of its own.
- A one-page checklist in easy English: how to open it past Apple's warning, what to allow, 15 things to try, and what to send back.
- It is a workflow file, not a public download. The website says macOS is in preparation.

## Part 5 — The website and the book

**One idea.** The website is a desk. On it lies the closed KeyXtend book, and beside it two real-looking keys: "Windows" and "Linux". A click on a key shows the download choices; a click on the book opens it. All of it is one HTML file that works without the internet.

**Like paper.**

- A cloth cover with the icon pressed into it opens first. The page block has a real thickness that moves from right to left as the reader goes on.
- A turning page bends, shows its back, and throws a soft shadow on the pages beneath. Jumping far turns several pages quickly.
- A ribbon keeps the reader's place. A quiet paper sound can be turned on. At night the desk gets a warm lamp, and the paper a soft dark tone.
- The paper is white, not cream, with a fine grain; colours and type come from KeyXtend's own themes.
- The Arabic book opens from the right and turns the other way.

**A guidebook, not a practice book** (owner, 2026-12-22, in place of the small working keyboard planned here first). Each lesson has large real screenshots of the running keyboard and its steps. The reader tries them on the real keyboard, not inside the page.

**A lesson** is a double page or more: what it is and when it helps, then numbered steps beside pictures with matching numbers. Under them, only when true: *Good to know*, *Careful*, *Not possible yet*, and *On Linux* where it differs.

**Sections:** Start · Type · Mouse · Scroll · Shortcuts and power · Word suggestions · Copy history · Quick-fill · Selected text · Voice typing · Snip and recording · Look and settings · Windows, Linux and Mac · When something goes wrong · About, privacy and thanks.

- "When something goes wrong" starts from what the person sees, for example "The keyboard does not appear", and gives the fix.
- "Windows, Linux and Mac" tells every difference in `docs/systems.md`.

**Rules.**

- Left clicks only; nothing scrolls or drags. Keys of a real keyboard work too.
- The page has a fixed size that scales to the window. On a narrow or upright screen one page shows at a time.
- Text reaches 4.5:1 contrast. With "reduce motion" pages change at once. A "plain text" key shows the same words as a simple page for screen readers and printing.
- Screenshots come from the real app by a tool, with made-up data, in each language, so a later version renews them all. No private data can appear.
- Easy words: short sentences, one idea each. The owner reads the Arabic and the French before publishing.
- Every feature the app offers has a lesson; a test compares the two lists. Every default value in the text comes from the settings schema.

**The video.** A short film for social media, of professional quality, made after the book from the same real screenshots, icon and colours. It ends with the website's address.

- The tool is chosen first: several are compared on free use, licence, quality and what this PC can run, with a small sample from the best two.
- The owner decides between their own voice, a made voice, or music with words on the screen. The film is clear without sound in any case.
- It shows only what the app really does, and no private data.

## Part 6 — Publishing

- **Texts:** the user agreement (free to use and share the original file, no selling or copying, Qt's parts stay replaceable as the LGPL asks, no warranty), the privacy page, the release notes and the README. The owner knows that no lawyer has read them.
- **A version tag** makes GitHub build the installer, winget's listing files, the `.deb`, the Linux folder, a portable Windows folder, fingerprints, the parts list (SBOM) and the proof of origin, as a draft release.
- **The owner's yes** is asked for each of these: the push, the draft, publishing the release, the website, the winget listing, the repository's new description, and each announcement.
- **Order:** website and release, then winget, then the announcement with the video. Neither winget nor anyone else's check holds the announcement back. Announcement texts are drafted for the places the owner picks.

## Data that leaves the computer

| What | When | To |
|---|---|---|
| A request for the version file | Weekly, only after a yes | GitHub Pages |
| Nothing else new | | |

## Constraints

- The invariants of `ARCHITECTURE.md` hold: the app has no network code, the new-version job lives in the worker, and only platform crates call the system.
- Nothing is hardcoded: addresses, names, times and sizes live in settings, tokens, translations or workspace metadata.
- The download stays within 80 MB, the start within 800 ms and the memory within ADR-0070's limits.
- Public files name Sami Rajichi and the GitHub page, and nothing else personal.

## Left to the builder

- The names of crates, ports and settings; the helper's calls; the strip count and timing of a turning page; the exact page list inside each section.

## Sources

- uiAccess needs a trusted signature and Program Files: [Microsoft](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-server-2008-R2-and-2008/dd834830(v=ws.11))
- Signing options and SmartScreen: [code signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), [SmartScreen reputation](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation), [Smart App Control](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions)
- The warning and winget: [SmartScreen reputation](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation), [winget's list](https://learn.microsoft.com/en-us/windows/package-manager/package/repository), [its policies](https://learn.microsoft.com/en-us/windows/package-manager/package/windows-package-manager-policies), [its source, `DownloadFlow.cpp`](https://github.com/microsoft/winget-cli/blob/master/src/AppInstallerCLICore/Workflows/DownloadFlow.cpp)
- Store: [account](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), [policies 7.20](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies), [certification](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-certification-process), [how packaged apps run](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes)
- Administrator protection: [Microsoft](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/administrator-protection), [developer guidance](https://blogs.windows.com/windowsdeveloper/2025/05/19/enhance-your-application-security-with-administrator-protection/)
- uiAccess in MSIX: [WindowsAppSDK issue 1669](https://github.com/microsoft/WindowsAppSDK/issues/1669)
- SignPath: [terms](https://signpath.org/terms), one project's [refusal](https://github.com/JUhalt/PaperRoute-Tracker/pull/275)
- macOS: [opening an app Apple has not checked](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unidentified-developer-mh40616/mac)
