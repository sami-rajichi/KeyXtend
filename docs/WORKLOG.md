# Work log

Newest first. One entry per implemented feature or fixed issue: a timestamp plus 3–4 sentences at most.

Older entries: [P11 to P12](worklog/p11-p12.md), [P8 to P10](worklog/p8-p10.md), [P4 to P7](worklog/p4-p7.md) and [P0 to P3](worklog/p0-p3.md).

## 2026-12-19 20:06 — P15 done: Linux in full, macOS built
The owner's checks pass on Windows (15 steps, then 4 more on the last build) and in the Linux test PCs, on KDE and GNOME. macOS builds and passes its live checks on GitHub's Macs; nobody has used it by hand on a Mac yet, so it is not offered. P14, the release, is next, with the owner's new ideas saved in its notes.

## 2026-12-19 19:38 — P15: Linux desktops no longer maximise Settings
GNOME maximises a new window that covers over 80 % of the free space, so on a small scaled screen Settings opened maximised, and a later scale change drew it cut off. Settings now says its size is fixed on X11 (`floats.js`, `SettingsWindow.qml`), so no desktop maximises it; Windows is untouched. Opening, a scale change while it shows, minimise and restore were checked on GNOME (X11) and KDE (Wayland). The X11 sessions of both now pass at 150 % too, which ends gate G16.

## 2026-12-19 19:08 — P15: the keyboard stays whole when KDE's screen scale changes
After a new scale KDE left half the keyboard off the screen, and a restarted one had only the top-left corner. KWin leaves unmanaged windows where they lay until they move, and writes the free area still in the old scale. The guard now moves each of our windows a pixel and back (`x11/nudge.rs`), and the area is read in the right scale (`x11/settle.rs`). Both were seen at 100, 125 and 150 % in the KDE test PC; each new test failed without its fix.

## 2026-12-19 18:22 — P15: six findings of an independent review, fixed
The Linux mouse hook could take a mouse while a button was down, so the desktop never heard it come up; it now waits until all is up. It also lets go of the mice at once when another user comes in front, and its guard takes the copies away after a stall (ADR-0107). Paste after a click no longer follows letters from a real keyboard, on any system. Each was checked in the GNOME test PC, the first and the last also against the build before.

## 2026-12-19 17:20 — P15: Paste after a click on Linux too, and the strip stays above the keyboard
The owner missed Windows' Paste button after a click into text: most Linux apps hide where the caret is, so it never showed there. The look now tells the caret's place in the text instead, and Paste sits by the keyboard for five seconds (ADR-0106). A caret an app moves late, up to `click_ms` after a click, is still that click's, on every system. The strip also went below a keyboard that was moved up; it now goes above while there is room.

## 2026-12-19 16:37 — P15: the mouse no longer freezes when one device moves and another clicks
In the owner's KDE test PC a drag left the left button pressed for good: VirtualBox moves through one device and clicks through another, and the mouse hook pressed on the first and let go on the second. A release now goes to the copy that holds the press (`pointer/held.rs`), and a device pulled out in the middle lets go too. The same could happen on a real PC with two mice, or a head pointer beside one. Four of the new tests were seen to fail without the fix, and the drag, the hold, Grab and the pull-out pass in the test PC.

## 2026-12-19 15:57 — P15: the live Mac test reads its first click
Its script emptied the test app's log while that app kept writing at its old place, so the first line after it began with empty bytes and a click there was never found. A lost focus used to take that line, which hid it until the keyboard stopped taking the focus at its start. The emptying served only the one-time scroll probe, so both are gone; a wrong key now prints what the test app saw.

## 2026-12-18 23:56 — P15: Redo, and a terminal's Copy and Paste, in Arabic on GNOME
GNOME's newer apps find no letter of another layout while Shift is held, so on the Arabic layout Ctrl+Shift+Z, C and V do nothing there, on a real keyboard either. While the layout in front lacks the letter, GNOME now gets Ctrl+Y for Redo, and Ctrl+Insert and Ctrl+Shift+Insert in a terminal (`shortcuts.toml`, `foreign`). Firefox, GNOME's text editor and its terminal were seen to take them; KDE's terminal takes the usual keys in Arabic.

## 2026-12-18 23:35 — P15: Copy and Paste in Linux terminals
A terminal there takes Ctrl+Shift+V to paste and stops its program on Ctrl+C, so a pasted dictation or history item never arrived, and the Copy button could stop a running command. The focus watch now tells the shortcuts service when a terminal is in front, and Copy and Paste then send the terminal's own keys (`shortcuts.toml`, `terminal`). Terminals that tell screen readers nothing, such as kitty, still get the plain keys.

## 2026-12-18 23:35 — P15: seven faults an independent review found in the Linux adapter
Each microphone check could leave a connection to the sound service open, and enough of them would have silenced every app. A clipboard write given up could still happen later on KDE, two copies at the same moment could leave an empty one on X11, and a slow start of the accessibility service switched the box watch off until a restart. Caps Lock lifted borrowed letters on X11, a slow key store still made the spare key file, and a restarted one was not asked again. Each has a test that was seen to fail without its fix.

## 2026-12-18 23:30 — P15: a read-through of the macOS adapter
All its files were read again for faults, and four were fixed. An app's accessibility watch now ends on the main thread, as macOS could still be inside its notice while another thread freed it. A lost network disk no longer holds up the backup folder list, the threads of ours no longer keep every answer about the app in front until they end, and the window guard leaves the menu-bar icon's own window alone. The macOS checker passes here; GitHub's Mac runs the tests.

## 2026-12-18 22:14 — P15: suggestions know the box in front from the first letter on Linux
A text box that held the focus before the keyboard started, or got it back from a GNOME menu, stayed unknown, so "coe" offered no "cœur" until a click elsewhere. Its first moved caret now counts when the box itself says it holds the focus, the rule the selection chips already had. GNOME also keeps a text of no length after an app closes; that now counts as an empty clipboard, so a dictation's rest is pasted over it.

## 2026-12-18 21:46 — P15: a plain message when saved data stays locked
On a Linux PC that signs in by itself the system's key store stays locked, and the clipboard history and Quick-fill then said they "stopped after an error". They now say the computer did not unlock their saved data, with Try again, in English, French and Arabic. A module tells it with `ModuleError::Locked`, and the kernel picks the notice.

## 2026-12-18 21:03 — P15: the keyboard leaves the front app alone as it starts on a Mac
Qt brings the app it starts in to the front, so on GitHub's Mac the test app lost the focus once, even with our keyboard packed as an agent app. The macOS adapter now sets Qt's own variable against that (`qt.toml`). The live test's mouse now steps onto the page as a hand does, and scrolling passes there. In the run after it the app in front never lost the focus.

## 2026-12-18 21:03 — P15: settings rows that do nothing on a system are hidden
Linux showed rows that change nothing there: "Apps that need real key presses", "Stop at the end" and Snip's two video rows; macOS showed the first two. Each system's `ships.toml` now names them (`hides`), and the kernel's Settings desk leaves them out with their values kept (ADR-0105). The history shortcut's switch hides by itself where the system has no such shortcut, as on GNOME.

## 2026-12-18 21:03 — P15: accented letters and foreign words on Wayland
A dictation holding a letter the layout has no key for, such as French "É" or any English over Arabic, was refused whole on Wayland. Accents now go by their dead keys and capitals like "É" by Caps Lock, as a hand types them, and voice typing pastes what still has no key, such as "œ" (ADR-0104), even right after a sign-in, when nothing was copied yet. A suggestion the layout cannot type no longer erases the letters already typed, and a notice says why it was not typed. In the GNOME test PC a French dictation with "Ça", "À", "Noël" and "bientôt" types whole.

## 2026-12-18 20:21 — P15: the app's sounds on Linux
Linux now plays the same clips as Windows, for keys, the mouse module and voice typing. The speaker's thread moved from the Windows adapter to `kx_platform::speaker`, and Linux mixes the clips into one stream that PipeWire or PulseAudio plays, with no C library (ADR-0103). A PC whose only sources are its speakers' echoes now answers "No microphone was found" instead of listening to itself. In the GNOME test PC each tap gave one whole sound, the stream rested 3 s after the last, and sounds came back by themselves after the sound service restarted.

## 2026-12-18 19:47 — P15: voice typing on Linux
The worker now hears the microphone through ALSA and writes with the same engine as on Windows, whose nine processor parts sit beside it in the package (ADR-0101); logind's lock and sleep signals stop a dictation. In the test PCs EN, FR and AR dictation types into KWrite and GNOME Text Editor about 5 s after Stop, and a lock closes the microphone in 0.5 s on GNOME and 1.1 s on KDE. A lock watch the system refuses at login is asked for again at each dictation. The package is 79 MB of its 80 MB budget.

## 2026-12-18 19:47 — P15: downloads and cloud voice on Linux and macOS
The worker's downloads and cloud calls used WinHTTP alone, so elsewhere each one failed as no connection. Linux and macOS now share one adapter on rustls with AWS-LC and the system's trusted certificates, and a small HTTP/1.1 of our own that keeps a key in one wiped block (ADR-0102). A review found that a handshake stopped partway passed as done and that a chunk line without a digit ended a cut answer as whole; both are refused now, each with its test.

## 2026-12-18 19:47 — P15: a folder's path in Arabic, and page numbers in the new language
On the Models page in Arabic, a path's slash and the free room beside it jumped places, on Windows too. The path is now drawn apart from the words, as ADR-0022 asks. A pager kept its "1 of 2" in the old language after a switch, as it asked for the text directly; its words now come with the others and are renewed with them.

## 2026-12-18 13:36 — P15: the mouse module on Linux grabs each mouse and speaks through a copy
Linux has no low-level mouse hook, so each mouse is now grabbed through the kernel and spoken through a `uinput` copy, and the engine decides every press on X11 and Wayland alike (ADR-0100). A one-time udev rule, set through the system's own password window, opens mice and copies to the signed-in user, never keyboards; a guard gives every mouse back if the hook stalls. GTK took a press that a move followed within 50 ms for one made at the move, so what follows a press the hook makes now waits 80 ms. On the test PC, hold-to-right-click, quick clicks, Grab, drag-select, a mouse plugged in later and a clean quit worked in KDE (Wayland and X11) and GNOME (Wayland).

## 2026-12-18 13:35 — P15: the selection chips on Linux
The chips now come from the accessibility bus (ADR-0099): the box's kind, its selection and line boxes, with Translate's text read only at its click. Where an app hides its place (most Wayland apps, GTK 4 apps and KWrite on X11 too) the strip sits above the keyboard and any notice; KDE apps send no selection event, so a caret's move stands for it. GNOME's shell takes the focus as a menu closes and the app never says it got it back, so a change in another app's focused box is now followed too. Copy, Cut and Paste worked in GNOME Text Editor, KWrite and a GTK 3 box on KDE (Wayland and X11) and GNOME (Wayland).

## 2026-12-18 10:26 — P15: KDE's clipboard goes through Wayland's data control
KWin shared copies with X11 only while an X11 window was active, so on KDE Wayland the history missed copies from Wayland apps. Where the compositor offers `ext-data-control-v1`, a watch and a writer now use it, each on its own connection and thread, with the shared format and mark rules and pipes bounded per piece (ADR-0098; MIT crates and the protocol's HPND notice, accepted by the owner). In the KDE test PC four tests pass, one with a GTK app that pastes our copy and is heard copying, and the app's history kept a Wayland app's copy.

## 2026-12-18 09:46 — P15: a key file stands in for a locked Linux key store
An autologin PC keeps its key store locked, so the clipboard history and Quick-fill kept nothing across a restart. While the store is missing or locked, a random wrap key in `keyguard/wrap.key` (0600, in a 0700 folder) now stands in, and opening tries the store's keys and then the file's (ADR-0097). In the KDE test PC a copy made under a locked store opened after a restart, and again once the store was unlocked; with the store open, no key file is made.

## 2026-12-18 09:27 — P15: Linux has its own start and memory limits
The owner set Linux's v1 limits at 1000 ms and 150 MB (ADR-0096), as the test PCs draw in software and read 0.58–0.87 s and 129–139 MB. They live in `kx-gates-linux.toml` and spec §10's two new Linux rows, which a kx-gates test holds equal, and take `[g8]`'s place on Linux. Commit and idle CPU stay ADR-0070's.

## 2026-12-18 08:30 — P15: a Mac keyboard hears a later copy's command
On GitHub's Mac a later copy's Show or Quit was never heard, so Quit from a second launch did nothing. macOS refuses a read timeout on a socket whose sender already went, and its whole-word read gives nothing when the wait runs out, where Linux gives what came. The word is now read by polling with a deadline, with no socket option, and a stop flag ends the thread, as macOS may report only the copy when both it and the wake are waiting. Tests check each step alone.

## 2026-12-18 07:45 — P15: a Mac keyboard stops listening for later copies
The thread that hears later copies waited in `accept`, and only Linux wakes it when the socket is shut down, so on macOS stopping it hung the tests and would hang a quit. It now waits on the socket and a wake pair at once, and dropping the pair's other end ends it on every system. The accepted socket is made blocking for its timed read, as macOS passes on the listener's mode.

## 2026-12-18 07:26 — P15: Linux budgets, and one OpenGL device for every window
kx-gates gains `g8 linux`: it times the start to the keyboard's first window over X11, and reads the made-in-memory pages and CPU time from `/proc`, against ADR-0070's limits. Its first run read 192 MB, as Linux gave each window its own OpenGL context. Linux now shares one, as Windows shares its Direct3D device (ADR-0095), and the device test runs on Linux, in CI under Xvfb. The four sessions now read 129–139 MB, 0.58–0.87 s and at most 0.6 % idle CPU in the software-drawn test PCs.

## 2026-12-18 05:15 — P15: Snip's toolbar shows at once on KDE
On KDE, Snip's toolbar showed 1–2 s after the frozen screen. KWin takes a new window in only once it has drawn, after Snip has already laid it, so the frozen screen covered the toolbar until the next guard run. Each new Snip stage on X11 now asks the keyboard's guard for one quiet run, and in the KDE test PC the toolbar follows within one screenshot (0.6 s).

## 2026-12-18 05:03 — P15: Mac scrolling places its wheel event
GitHub's Mac showed the scroll pad doing nothing: an unplaced wheel event goes wherever the pointer is when macOS handles it, so the trip back often won the race. The probe showed that a wheel event carrying its place scrolls fully, so the adapter now sends that, then brings the pointer back at once. The next Mac run checks it with the probe's same case.

## 2026-12-18 05:00 — P15: KDE's Emoji button, and three CI fixes
On KDE the Emoji button failed from French and Arabic: on X11, KDE reads a chord in the first layout and never sees a borrowed key, and on Wayland it was refused. It now asks KDE's Emoji Selector by its shortcut's action over D-Bus, which opens it from every layout in both sessions. CI's first full run found three test faults: the Mac table's Backspace and Space keys had no names in the tips, the Windows tray fake answered a call after the test had seen it, and Paste at once timed its gap after telling the asker, so the clipboard could come back late.

## 2026-12-18 03:30 — P15: the tray's Dictation and Snip rows follow their keys
On KDE the tray menu offered Dictation, which does not ship on Linux, and a click only showed the keyboard. While the Dictation or Snip key is dimmed because its module does not run, its tray row is now dimmed too, says "Dictation is off" or "Screen snip is off" in the system's language, and does nothing. The same holds on Windows while dictation is turned off.

## 2026-12-18 00:40 — P15: the lam-alef key types two letters on Linux
xkeyboard-config's Arabic layout gives the lam-alef key one presentation form (U+FEFB), which KDE passed on as is, while Windows types lam then alef. The Linux key map now spells the four lam-alef forms as their two letters, so the key shows and types "لا" on every desktop, and search and word suggestions see plain letters. Checked on KDE Plasma: the Arabic special-key list passes 22 of 22.

## 2026-12-17 22:50 — P15: the Dictation and Snip keys say when they are off
Where dictation or Snip does not run, as dictation on Linux, their key looked ready and did nothing. Both now dim with a tip, "Dictation is off" or "Screen snip is off", in the three languages, as the mouse, scroll, power and Quick-fill keys already did. The same holds on Windows when dictation is turned off.

## 2026-12-17 22:50 — P15: the keyboard stays above Snip's editor after a save
The editor leaves while the system's Save dialog shows and came back over the keyboard. A guard run now puts the keyboard on top again once that dialog closes. The log also names only the first window that a system cannot keep out of captures, not all sixteen at each snip.

## 2026-12-17 20:53 — P15: the suggestions follow a click inside the same box
On Linux and the Mac no program hears a click elsewhere, so after a click in the same text the bar kept the words of the old place. Apps do tell when their text cursor moves, so the box's watch now passes that on, with no text (ADR-0094). A move our own keys do not explain reads the box again once the cursor rests for `caret_ms`, and so does a box that becomes writable, as Text Editor's once its file is loaded. The bus's events are now heard in the order they came, for GNOME's language switch leaves a window and gives its box the focus back in one instant. Windows is unchanged.

## 2026-12-17 20:53 — P15: scrolling and the scroll outline on GNOME
Apps that still run on X11 did not scroll on Wayland: they take the first wheel turn after the pointer came as their starting point, so the wheel now moves a hair first. The outline follows the window's visible edge instead of its shadow, and stays under the keyboard when our other windows come up.

## 2026-12-17 10:55 — P15: a Mac key carries only its own marks
The live test on GitHub's Mac showed that after an arrow or Delete, macOS took every later key for one with Fn held, so Cmd+C, paste, undo, save, print and find did nothing. Each event now says its own marks from `keycodes.toml` and drops what the one before left over. The live test also prints the app's log and what came before a lost focus.

## 2026-12-17 10:45 — P15: typing on Wayland comes back after a screen lock
GNOME ends our typing link each time the screen locks, so the keyboard typed nothing until it started again; a slow PC at sign-in did the same. The link's thread now rests, and the next key, shortcut or scroll brings the link back without a dialog and waits a moment for it (ADR-0093). Nothing asks on its own, so a link the user stopped stays stopped until they type.

## 2026-12-17 10:30 — P15: the scroll pad on macOS
The pointer goes to the window last pointed at, turns the wheel and comes back in one go, under the permission typing already has. The run itself is now shared with Linux in `kx-platform-unix`. A one-time question on GitHub's Mac (`tools/mac-live/wheel.swift`) tells whether the wheel can turn there without the trip; ADR-0091 follows its answer.

## 2026-12-17 10:25 — P15: the clipboard history on macOS
macOS tells no one of a copy, so a thread of ours looks at the pasteboard's change count and reads each new copy off the main thread (ADR-0090). Copies that password managers mark stay unread, and our hidden writes stay on this Mac. The rules that choose and cap a copy's parts are now one set in `kx-platform` for Linux and macOS.

## 2026-12-17 10:20 — P15: our windows keep their order on GNOME
GNOME drew our unmanaged windows in the order they came, so Snip's shadows greyed its windows and the editor covered the keyboard. One pixel of ours now lies under everything, which makes GNOME follow the order we ask for, and a window that shows goes on top as on Windows (ADR-0092). Frozen screens always go back under the keyboard.

## 2026-12-17 10:10 — P15: Snip on Linux
Snip takes a region or a whole screen on Ubuntu, with its editor, Copy and the system's Save dialog (ADR-0089). On X11 it also takes a window; on Wayland the desktop asks the user once and tells no app of another's windows, so that key dims with a tip, as do both video keys. The keyboard comes back as its bubble once the picture is taken. On every system the keys now go to the Save dialog while it shows, so a name can be typed.

## 2026-12-17 09:50 — P15: "Try again" opens a key store unlocked later
One refusal left the key store out until the app ended, so the clipboard history's and Quick-fill's "Try again" failed even after the user unlocked their keyring. Now only a store that let a wait run out rests, for `rest_ms`, and any fault drops the connection, so the next call opens the store anew.

## 2026-12-17 09:00 — P15: word suggestions, Quick-fill and the Power key on macOS
The Mac adapter now knows the box in use through the accessibility elements (ADR-0088), keeps the wrap key in the login keychain (ADR-0087), opens macOS' own Shut Down dialog, and lists the disks and each cloud account's folder for the backup box. What both key guards do moved to `kx-platform-unix`. All of it is written from Apple's documentation and runs on GitHub's Mac only, until a friend's hands-on after P14.

## 2026-12-17 03:20 — P15: a copy GNOME keeps on is told once
When the app that copied closes, GNOME keeps its plain text alone on the clipboard, and the history listed the same copy twice. The Linux watch now remembers the last copy by keyed marks, never its text, and tells nothing new when what comes is only a part of it. A live test closes the copying app and hears one copy.

## 2026-12-17 02:45 — P15: Quick-fill and its backup places on Linux
The rules of the backup box's places (cloud folders, the folder list, finds, capped reads, writes in one step) moved from the Windows adapter to `kx_platform::places`, tested on every system; Windows keeps its drives, hidden entries and error codes. Linux lists the home folder, sticks and disks from the kernel's mounts and the cloud apps' own folders, so Quick-fill now ships there. A read refuses a pipe, and on Linux the folder is flushed after the rename, so a stick pulled out at once holds the new box.

## 2026-12-17 02:30 — P15: word suggestions on Linux
The bar suggests words on Linux from the box in use, read over the accessibility bus on X11 and Wayland alike (ADR-0086), under the same run as Windows. Password boxes, terminals and boxes of unknown kind are never read, and it turns on the session's accessibility switch, as Firefox and Qt tell nothing without it. The word packs are mapped by one Unix adapter and ship in `bin/words`. Reading the list of mounted disks is now one module for the disk room and the clipboard.

## 2026-12-17 01:51 — P15: the worker starts on Linux and macOS
`keyxtend-worker` starts through `posix_spawn` with two pipes, a short list of variables and every other file closed (ADR-0085). On Linux it can gain no right and its memory is capped before its first ask; macOS has neither limit. Linux's package now holds the worker without the speech engine, for copied pictures and, later, vault backups. Live tests start real processes and list what they inherited.

## 2026-12-17 01:46 — P15: clipboard history on Linux
The history watches, reads and writes X11's `CLIPBOARD` selection on X11 and Wayland, as GNOME keeps both in step (ADR-0084). Large copies go in pieces, a copy with the password managers' hint is never read, and files on network disks are never looked at. The rules both systems share moved to `kx_platform::clip`. KDE on Wayland may miss copies until a data-control client is approved, and a PC that logs in by itself has no unlocked key store, so the history says it keeps nothing there.

## 2026-12-17 01:41 — P15: the scroll pad on Linux
The pad scrolls the window the user pointed at by a trip of the pointer, there and back in one write: `XTest` on X11, the portal's EIS pointer on Wayland (ADR-0083). The system's one dialog now asks for the pointer beside the keyboard, so a token kept before asks once more. GNOME keeps an unseen window over the whole screen, which drew an outline round it; a window that draws nothing now counts as none.

## 2026-12-17 01:20 — P15: the Power key on Linux
The Power key opens GNOME's or KDE's own power dialog, asked for over D-Bus, and only the user answers it; another desktop has none, so the key says it did not open. GNOME's session manager has no starter file, so whether it runs is asked before anything is started. The tests talk to a stand-in on a private bus, never to a real dialog, and the owner's hands-on on Linux confirms it before the merge.

## 2026-12-17 00:50 — P15: windows land right on a Mac, and a live test there
macOS places windows in points, so the keyboard, its pop-ups, outlines and overlay no longer multiply by the screen's scale there (`units.js`); Windows and Linux are unchanged. `tools/mac-live` starts the real keyboard beside a plain app on GitHub's Mac, clicks its keys in English, French and Arabic by the names a screen reader hears, and checks what arrived and that the app kept the focus.

## 2026-12-17 00:30 — P15: typing on GNOME's and KDE's Wayland
GNOME before 49 and KDE never say over EIS which layout is in use, so on Wayland each key was planned in the first layout: Arabic letters were refused, and a French shortcut pressed the wrong key. Letters and shortcuts now share one route that takes the layout from GNOME's own order or KWin's answer until the compositor says one. Caps Lock, never said either, is read from the keyboards' lights, or from our own presses where there is none.

## 2026-12-16 23:58 — P15: every screen fits in Apple's font
Apple's UI font sets wider than Segoe UI, and 54 Quick tests failed on GitHub's Mac. Arabic on macOS now takes the bundled Plex font and key words print smaller there (ADR-0082). A clip's chip and a service's marks move beside the title when their line would not fit, and notes and hints take the lines their place holds before a word is cut, on every system.

## 2026-12-16 23:55 — P15: the macOS adapter, and what it shares with Linux
`kx-platform-macos` now types and sends Apple's own shortcuts with Core Graphics, reads and switches the input sources, keeps our panels in the level Apple gives assistive tools, and gives the screens, the menu-bar icon, the look, links and Finder. Its tables and plans are pure and tested on every system, and a small workflow builds it on GitHub's Mac in minutes. The one running copy and the calendar moved to `kx-platform-unix`, which both systems use (ADR-0081). Nothing ships on macOS before a check on a real Mac.

## 2026-12-16 23:05 — P15: five GNOME bugs the virtual PC showed
A window that floats over the user's app is now unmanaged on X11 and XWayland (ADR-0080): GNOME opened each new app behind the one in front while ours stayed on top, and pushed the keyboard's shadow back inside the screen as a grey band. Super tapped alone waits for the click on it to end, as GNOME and KDE ignore it while a button is down, so Activities opens. Emoji sends whichever of IBus's two chords the layout in use types, lending one a spare keycode on X11 in Arabic. The Task Manager button starts GNOME's System Monitor through the user's systemd, as GNOME has no shortcut for it and we start no process.

## 2026-12-13 15:00 — P15: the language key on GNOME, and commands without a session
GNOME undoes an XKB group lock, so the language key now switches through GNOME's own layout shortcut and reads the layout in front from its most recently used list; one press reaches any of three layouts. A command to the running copy, such as `--quit`, no longer needs a graphical session. Two Qt Quick tests that failed only on CI's machines pass: a language's own name keeps one line of its font's height, and the tests run the render loop the app pins.

## 2026-12-13 12:20 — P15: Quit in Settings
Plain GNOME shows no tray, so KeyXtend had no Quit there; Features and system now has a Quit row on every system, with the tray's power icon. One click takes the tray's own quit path, which sends Settings' waiting changes first, and it still works on a section a newer version saved. Settings rows now measure their lines unhinted, as they draw them, so the Arabic hint fits at 640×400.

## 2026-12-13 10:45 — P15: the Linux review's fixes
Six reviews of every changed file found no blocker, and their fixes are in. A borrowed X11 key now carries its character on both levels, so "É" no longer types "é"; Wayland typing lets go of held keys when its link fails, and its portal steps have time limits. The command flags, owner-only folders and plain platform are shared by Linux and macOS, the Linux copy check takes its folder mode and command names from them, and one setter pins Qt's variables. CI now runs the Linux bus and Xvfb tests and builds the Linux folder, whose ELF paths match exactly.

## 2026-12-13 07:00 — P15: KeyXtend runs on Linux
One start-up now serves every system through an `Os` trait, and each platform's `ships.toml` lists the modules it offers, so Linux and macOS start only layouts and the keyboard while the rest answer through shared "not on this system" adapters (ADR-0076). `kx-platform-linux` keeps our windows above and unfocused over X11, also on Wayland through XWayland (ADR-0074), and types, sends shortcuts and reads layouts over XTest on X11 and the RemoteDesktop portal's EIS on Wayland, asked once with a kept token (ADR-0075). It also gives the tray, the look, links, folders, one running copy, the key guard, memory, calendar and disk room, and `cargo xtask stage` builds a Linux folder whose libraries all resolve by `$ORIGIN`. Each part is tested on Windows and in WSL, X11 parts under Xvfb; the hands-on in GNOME and KDE virtual PCs comes next.

## 2026-12-13 06:55 — P15: macOS on GitHub's Macs, and fonts per system
A `macos` CI job on `macos-26` lints and tests every package with Qt, and `kx-platform-macos` holds the shared folder and ships tables until its ports are written. A theme can name each system's fonts, so Native draws Ubuntu Sans on Linux and the system font on macOS; Linux's Arabic takes the bundled IBM Plex Sans Arabic, as Noto Sans Arabic's tall lines overflowed the panels. The macOS system key shows "cmd" and Linux's our own penguin drawing (ADR-0078), checked in every theme and language.

## 2026-12-13 02:45 — P15: the Settings window fits the work area
Settings took a fixed 880×560 window, so at 1920×1080 and 200 % its footer fell off the screen; now its size is cut to its screen's work area, never under 640×400, and it fits again when the screen, scale or work area changes (ADR-0077). Each page holds the rows that fit at a slot's least height, notes counted, and Keyboard parts, Arrange and Translate fit their room without shrinking any text. A Quick test checks every page and sub-page at 880×476, 880×448 and 640×400 in English, French and Arabic; the page heading moved into its own file.

## 2026-12-13 01:35 — P15: Linux CI builds the app with Qt
The Linux job now installs Qt 6.11.2 with its few system packages, then lints and tests the app, `kx-ui` with Qt and the icon test tool, and runs every Qt Quick test offscreen through one shared action. `kx-ui` is also linted and tested without Qt, and Qt's library folder reaches only the steps that start Qt. Windows-only test parts (the device check, the stage agreement) now skip elsewhere, a voice test takes neutral paths, and the font helper tells FreeType from Windows' engine.

## 2026-12-12 21:00 — P15: the cloud suite flake
The hosts' scripted worker kept one shared pipe for every worker it started, so an earlier job's late goodbye could close the next job's notes; on a busy CI machine the cloud suite then read `Gone`. Each scripted worker now has a pipe of its own, as each real worker is a process of its own, and two tests pin it. With the race window widened by hand the suite failed every run before the fix and passed after it; under load the old code failed 1 of 9,600 runs and the fixed code 0 of 19,200.

## 2026-12-12 17:00 — P13.5: voice typing models
Voice typing moved to transcribe-cpp 0.6.0, gained Cohere Transcribe 2.0 and 2.0 Nano, Nemotron Unified 0.6B and Rumble-2-Flash on this PC, and Gemini Transcribe 1, Voxtral Small, Qwen-Audio and MAI 2.5 in the cloud, while Lemonfox and the four hidden services left; `g22 bench --model` tries one model on every check clip. The Models page and Compare have a search line with provider chips, Compare reads five set texts per language with a Summary that adds up each model's results, and the panel keeps its place and size while dictating. Paste at once now works after any copy, and dictations never reach the clipboard history (ADR-0072, ADR-0073); gate G26 left CI, as the owner tests English, French and Arabic only. After the owner's Compare and G22, Cohere Transcribe 2.0 Nano is the default in every language it knows but French, which keeps Parakeet ([test report](test-reports/2026-12-11-p13.5-voice-models.md)).

## 2026-12-10 14:02 — P13: live runs, the hands-on check and the records
The hands-on check passed every step but high contrast, which was skipped, and the live runs and G24 are recorded in the [test report](test-reports/2026-12-06-p13-settings.md). G8's churn tail stayed above its 3 MB limit and scrolled commit 1.3 MB over its limit; both were accepted for v0.9, and P14 follows them up. serde_json moved to 1.0.157 for three new advisories, and the yanked serde and pin-project-lite versions moved too. P13.5, voice typing models, comes next, and P15 now runs before P14, so the release is last.

## 2026-12-10 13:57 — P13: the final review's fixes
Settings drops a refusal's note at each open, keeps another section's note after a write, names both the apps left out and the full list, and still names a number's ends with no value; the pointer badge hides over Settings, and the guard's pause timer is also set on the chain's root. The open apps' icon waits are `[ui]` settings, the size letters in the Size hint come from the size buttons' own texts, and the settings file's header says a value out of its range goes back to its default. A panic in `g8 lang` or G8 now still ends the test copy, and the docs, security notes and READMEs name what P13 added. RUSTSEC-2026-0620 is ignored with its reason, as it needs a nightly build on an AVX-512 processor.

## 2026-12-06 01:55 — P13: Hebrew leaves Translate into
Translate into now lists 21 languages: Hebrew left the list, with its `iw` alias and its names in English, French and Arabic. Hebrew keyboard layouts stay as they were. A saved target the list no longer holds, such as Hebrew, counts as none chosen, so the first Translate asks again and the strip and Settings show no target.

## 2026-12-06 00:25 — P13: the kept Settings window rests while hidden
Once closed, the kept Settings window no longer turns a starting feature's loader, and its wait for the next write ends with the close. A window closed while minimised now opens normal again. Settings' give-back also has the hidden window drop Qt's cached graphics, and the security note says the window keeps its last view, such as open apps' titles, until its next open.

## 2026-12-05 22:24 — P13: Settings stays ready after its first open
The live 40-round churn still grew with Settings freed at each close, about 0.9 MB a round over its last 20 rounds, and each close gave back little. Settings is now made at its first open and kept: a close only hides it, and its give-back still runs `[ui] settings_give_back_ms` later unless a reopen comes first (ADR-0068). Start and idle memory stay as they were, since nothing is made before the first open.

## 2026-12-05 18:09 — P13: whole garbage collections everywhere our code starts Qt
The owner accepted whole garbage collections (ADR-0071). The device and root QML tests now pin them as the app does, and the app logs `whole_gc` beside the frame timing, so a measured run shows its mode. A unit test holds CI's and the Quick test README's value equal to `GC_VARS`, and the ADR names the key highlight and animation budgets the next live G8 run rechecks.

## 2026-12-05 17:05 — P13: Settings' key and newer notes fit beside the pager
The click-only note and a newer version's note now use shorter words in English, French and Arabic, so they fit uncut on two lines beside the pager at scale 1 and 1.5. The fit test now checks the note a key leaves on every page, paged ones included, on a newer section that pages too, at the window's one size. The keys test also checks that a key sends nothing, that a sub-page change ends the note and that Arrange's Clear keeps its place, and the loader test checks that a stopped loader stands upright.

## 2026-12-05 15:43 — P13: whole garbage collections, after a crash in the Snip stack test
`tst_snip_stack` crashed Qt's test runner after a fixture change that only moved when Qt's garbage collector ran. Qt 6.11.2 collects in 5 ms steps, and a step can free a window's base-type children, such as `Glow`'s `Connections`, while Qt still makes the window; `QQmlConnections` then calls a freed method. The app and the Qt Quick tests now set `QV4_GC_TIMELIMIT=0`, so each collection runs whole (ADR-0071, proposed). `tst_gc_hole.qml` keeps a repro without our code for P15's Qt upgrade check.

## 2026-12-05 14:45 — P13: the click-only note, the word-actions hint and the mock-up's icons
Settings works by clicking only, so an arrow, Enter, Esc, Tab, Page Up or Down, Home or End with no text field focused now brings up a footer note that says so, until the next click or page change; a text field keeps its keys, and a newer version's note keeps its place. The word-actions switch's hint now says hiding it also hides the suggestions menu, named as the menu's own button names it. Nine Lucide icons from the mock-up replace their stand-ins in Settings, and a starting feature's loader turns unless motion is reduced.

## 2026-12-05 11:02 — P13: version 1's budgets from the live runs
After the third live run, the owner set version 1's limits from what P13 measured: a start within 800 ms (1600 in weak mode), idle memory within 130 / 170 MB and idle CPU within 0.5 % (ADR-0070). The old 500 ms and 100 / 140 MB stay as goals. G8's churn now runs 40 rounds and judges growth on its last 20, so a climb faster than 0.2 MB a round fails, and the gate's mouse hold may last 25 minutes. Spec §10 and the roadmap carry the new limits, and a kx-gates test holds them equal again.

## 2026-12-05 09:57 — P13: the banner, the strip, the bar and Snip's windows are made on first use
The notice banner, the selection strip and the dictation bar are now made at their first show and kept. Snip's windows are made and shielded at each snip and freed after it, with their memory given back after `[ui] snip_give_back_ms` (ADR-0068). Offscreen, the start fell about 10 ms and idle memory about 2 MB, while a snip takes 68–85 ms more to make its windows. G24 waits for that give-back before reading memory, and reduced motion no longer starts a zero-length legend rise.

## 2026-12-04 16:52 — P13: Settings made at each open, long text by distance field, and a quiet idle
The first live run showed Settings and the clipboard panel keeping tens of MB, and 2 % idle CPU from Snip's hidden record dot. Settings is now made at each open and freed at each close, its text and the clipboard titles draw by distance field with grey edges, and the dot pulses only while shown (ADR-0068, ADR-0069). Live, Settings' first open fell from +51.9 / +87.3 MB to +27.9 / +30.4, and idle CPU to 0.16 %.

## 2026-12-04 11:04 — P13: Quit always ends the app
The live session found a copy that took Quit but never ended, which blocked every later start: Settings refused its close, and Qt drops `Qt.quit()` when a window refuses. Quit now calls `Qt.exit(0)`, closes the copy's command window and shows an ending window. A new start waits `[ui] end_wait_ms`, then ends a copy stuck after Quit once and waits up to `kill_wait_ms` (ADR-0067). The rule that picks which process to end is pure (`instance/aim.rs`) and tested on every system.

## 2026-12-03 23:53 — P13: G7 types Arabic in the Settings window
G7 now runs on the product: it opens Settings with the keyboard's Settings key, in English, then in Arabic, and checks that the rail, the header buttons and Email endings' typed line keep their places. In Arabic it types a word with the keyboard's keys and checks that the caret stops only between letters and moves right to left. The toolkit test round's mirrored panel and its parts are deleted, and the move map says where each went.

## 2026-12-03 21:46 — P13: the themes' last checks
In high contrast, a lit language or page dot is now `Highlight` and an unlit one the key's ink, and only a lit dot may be `Highlight` in the contrast check; Stop's dots stay as they were. ET66's `legend_2` was nudged so its corner legends keep 4.5:1 tucked to the face. Dolch's Arabic marks sit about 1 px higher than the other themes', which no token moves alone, so the owner judges them; `shape.toml` and `icons.toml` were split by section.

## 2026-12-03 19:50 — P13: the Qt Quick tests wait for polish
A test that reads a place or size now waits for polish; a frame wait stays only where pixels are read or a new window must draw first. The offscreen failures in `tst_lang`, `tst_notice` and the 1.5-scale pictures were fixed at their cause; `tst_fit`'s offscreen check now reads the advance FreeType gives, gated on the platform's name, while the cause stays. The churn test waits for the keyboard's first guard, the tip test rests on each key as G8 does, and CI gives the Qt Quick tests 35 minutes.

## 2026-12-03 16:37 — P13: a language change gives memory back, measured by `g8 lang`
A language change rebuilt the keys' graphics but gave nothing back, so the first French and Arabic switches kept about 38 MB. One rule now drops the windows' cached graphics and gives freed pages back after a look or language change, and the clipboard panel's close does the same after `[ui] clip_give_back_ms` (ADR-0066). The new `g8 lang` starts cold with Arabic in front, switches languages 30 times, changes the look in Settings and opens the clipboard panel, and G8's churn now picks themes in Settings.

## 2026-12-03 12:21 — P13: Arabic text fixes
Harakat no longer count as letters in a short name, so عَرَب fits, and one bad `[layouts] short` entry drops alone. Short names, the system's names and legends share one cleaning, and a key's reader name loses hidden marks too. The space bar draws its pieces in the keyboard text's direction and elides inside its room, so `tst_order` passes without expected failures. Search ignores ZWNJ and ZWJ, except prediction in five languages whose packs still hold them.

## 2026-12-03 09:20 — P13: key labels and texts per system
The app sets the host system once (`HostOs`), and a text's per-system form comes before its plain one, so the bottom row reads Ctrl, Alt and the system key as each system prints them (ADR-0065). The system key's icon comes from `icons.toml` `[system_key]`. User texts say "the system", and tidy F6 refuses "Windows" in a user text outside a Windows-only key. The clipboard shortcut's row shows "For example" and the platform's chord as small keycaps.

## 2026-12-03 06:50 — P13: the effect switches work live
The hold ring, the mode badge and the button tips each switch in Sounds and effects, and the change shows at once. The hub gates each effect where it builds what QML reads, so a switched-off ring or badge never draws. Settings' writes now ask the app outside the window's lock, and Translate's preview follows the tips switch.

## 2026-12-03 05:15 — P13: Translate into
Settings' Translate into lists 22 languages in their own names, the user's first: English, French, Arabic, then the keyboard's other layouts. With no language chosen, the first Translate asks once with the user's languages and Later; the system's display language no longer picks the target. The strip's Translate key shows the target's badge and names it in its tip, and Hebrew goes to the site as `iw`.

## 2026-12-03 01:46 — P13: Settings' lists
Apps that need real key presses lists the chosen apps with Remove, and Add lists the apps open now with their windows' icons, ticked, then Add (n). Email endings adds one typed line checked as name.com, up to 20. Features on or off shows each feature's state, why one is off, failed or waiting, and Try again; lists page by five and keep Try again live.

## 2026-12-02 21:57 — P13: Arrange shortcuts and Keyboard parts
Arrange shortcuts shows the saved shortcuts as tiles; ticks number them, and Save order puts the ticked ones first, each page keeping its count. Keyboard parts hides the size buttons, the light/dark button, the word-actions button or the side block, with a live preview, and each part hidden beside the lane frees one word chip. With the side block off, Right-click and Grab turn off too, so no mode is left without its key.

## 2026-12-02 18:13 — P13: Settings' rows, theme cards and language key
Each row draws in the theme: steppers with their unit and range, switches, choices as keycaps or a sunken selector, and a pager under the page. A row whose switch is off dims and names that switch. The Look page shows a card per theme with its keyboard drawn live in light and dark, and one click picks it; the top bar's palette button is gone. Languages draws Carousel, Cycle and List as the keyboard's own language key.

## 2026-12-02 12:00 — P13: the Settings window
The side block's gear key and the tray's new Settings row open one Settings window, with its own icon, a grip, the section's name, Minimise and Close, and a rail of sections. It is the one window that takes the focus, and its close gives the focus back to the last app the user typed in (ADR-0064). Backup page opens Quick-fill's backup pages, after showing a put-away keyboard, and Open my settings folder shows the data folder.

## 2026-12-02 09:42 — P13: the Settings hub and its texts
The hub reads every section's page, values and check from the kernel's desk, which only the `ui` module may take (`EditSettings`), and gathers a burst of clicks into one write per section after `[ui] apply_ms`. Every row's name and hint is in English, French and Arabic. Quit sends writes that still wait, essential modules are never switched off, and Try again on a waiting feature acts on its provider.

## 2026-12-02 04:05 — P13: the last front window, the open apps and the lift cap
The platform now notes the last front window that is not ours and that the user can type in, and lists the apps open now with their icons (ADR-0064). The layout reader skips our windows, so with Settings in front the keyboard keeps the typed app's language. Past `[ui] lift_max` lift-backs within `lift_window_s`, the guard pauses for one window and logs once, then a timer lifts a window still down.

## 2026-12-02 01:32 — P13: page files for every section, and the feature states
Each settings owner ships a `settings-page.toml` with the design's rows in order, and new keys hold what Settings needs, such as `[ui] apply_ms`, the effect switches and the window's place. A test per owner checks its rows against its defaults, and that each number row's steps reach both ends of its range through the owner's check. A feature's state is now on, off, kept off, failed, blocked or waiting, and the clipboard's separator becomes a choice of lines.

## 2026-11-28 19:09 — P13: the Settings desk and its page model
The kernel serves a Settings desk that reads every section, tries changes with the owner's own check and lists the features, and `set_values` checks, saves and restarts the owner (ADR-0063). Timing a restart against a live apply showed a restart costs about as much as a save, so changes apply at once. A malformed section version now repairs each value alone, and the saved file opens with one line saying every limit shows in Settings.
