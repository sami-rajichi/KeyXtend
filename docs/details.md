# KeyXtend in detail

For the curious: what each part does, what the settings file can change, and where your things are kept. To learn KeyXtend step by step, with pictures, read [the guidebook](https://sami-rajichi.github.io/KeyXtend/). What Linux and the Mac do another way is in [systems.md](systems.md).

## Using the keyboard

- **Type** by clicking keys: the text goes to the app you were typing in, which keeps the focus.
- **Shift, Ctrl, Alt, AltGr and Win** stay held for the next key or click, then let go. So Shift + click and Ctrl + click work too, unless Mouse assist is switched off in Settings. Two clicks on Win open the Start menu.
- **Right-click and Grab** (the first two keys at the right) belong to the feature Mouse assist:
  - With Right-click on, press and hold the button still on something (1.5 s at first) to right-click it. A ring shows the hold, and short clicks and drags work as usual.
  - With Grab on, one click picks up what is under the pointer and the next drops it, to move files or select text without holding the button. Then Grab goes off by itself.
  - A badge at the pointer shows which mode is on, and a soft sound plays at each step.
- **The scroll pad** (the round pad): point at what you want to scroll, come back to the keyboard and tap an arrow.
  - One tap scrolls slowly that way, a second tap on the same arrow scrolls fast, and a third stops. Another arrow turns that way, slowly.
  - **Stop** shows in the pad's middle while it scrolls, with one dot lit for slow and two for fast.
  - It also stops by itself at the end of the page, at a click outside KeyXtend's windows, two minutes after your last tap on the pad, when the window closes, and when you close or minimise the keyboard. If there is nothing to scroll there, or it is already at the end, a short notice says so.
  - A thin outline marks what will scroll while the pointer is on the pad and all the time it scrolls. The badge at the pointer shows the arrow and "slow" or "fast".
  - The badge, and the stop at a click outside, need Mouse assist, so they rest while it is switched off.
  - Pointed at one of KeyXtend's own lists, such as the language list, each tap turns one page: ◀ or ▲ back, ▶ or ▼ on.
- **The shortcuts layer** (the key Shortcuts, at the top right):
  - Click Shortcuts and the side keys turn into shortcuts; the key lights up, and a second click brings the side keys back. The layer stays open after each shortcut, and KeyXtend always starts on the usual side keys.
  - Each shortcut shows its icon (F1 to F12 show their names), and its tip names it and the keys it sends, such as "Copy all (Ctrl+A, Ctrl+C)".
  - **Next**, in the bottom-right corner, turns the page, from the last back to the first. Its dots show which page is open, and its tip and screen readers say "Page 1 of 3".
  - A Shift, Ctrl, Alt, AltGr or Win clicked before a shortcut joins it (Lock PC goes alone), then lets go as after any key: Shift, then New tab, sends Ctrl+Shift+T.
  - Opening the layer stops the scroll pad, which hides until the layer closes; Right-click and Grab stay as they were.
  - Arrange shortcuts, in Settings, sets their order with clicks.
- **The Power key** opens the system's own power dialog, where you choose what to do or cancel; KeyXtend never shuts down by itself. It dims, with a tip, when the Power key is switched off, and a notice says so when the dialog cannot open.
- **The language key** switches the keyboard and the app in front to another installed language. Keys and tips follow the keyboard's language.
- **Arabic** words are joined and run from the right. The keys have harakat, and `لا` as one key. In Settings the parts of the window keep their places.
- **Word suggestions** (the words in the top bar) finish the word you type or guess the next one, from word lists for English, French and Arabic, and shorter ones for many other languages. A click types the word.
  - They learn your words and emails on this PC only. In a box that KeyXtend knows is a password box they neither show nor learn; in one it cannot tell, such as a terminal's, they can show but learn nothing.
  - After `@`, they finish the address with common endings; typing `@@` lists the emails you typed before.
  - The menu button at their end forgets a word, pauses learning or turns suggestions off.
- **Clipboard history** (the key with a clipboard and a clock): your copies, newest first, with a thumbnail for each picture.
  - Search ignores accents and harakat. A click ticks a row, and Insert (n) pastes the ticked rows into the app in front, texts joined by a blank line.
  - Pin keeps a row. Delete removes the ticked rows at once, pinned ones too; Delete all asks first and spares pinned rows. A row's preview pages long texts and shows pictures large.
  - Win, then V, on the keyboard opens it too; a switch in Settings, Clipboard history gives Win+V back to Windows.
  - Copies an app marks as private, as password managers do, are never kept.
- **Quick-fill** (the key with a small key on it; in a password box, a button in the top bar too): a notebook of saved values, which types one where you are typing.
  - **Save** a person, a login, a Wi-Fi, a card, a note or anything else with New. Letters clicked on the keyboard go into the highlighted line, and Paste brings in your clipboard's text and removes it from the history. Make one writes a strong password.
  - **Fill** with one click: User, Password or Both, which types the user, a Tab and the password, and never Enter. A value goes where the caret is, whatever kind of box it is, and never to the clipboard. Word suggestions never learn it.
  - **Search** ignores accents and harakat, and never looks in a hidden value. By label lists every value of one label, such as Phone. Typing `@@` lists your saved emails with a key icon.
  - **No unlock step:** anyone using your signed-in PC can fill, as with a browser's saved passwords. The files are stored encrypted and open only in your own account on this PC. [SECURITY.md](../SECURITY.md#what-we-promise) tells when that protects less, such as on an account without a password.
  - **The backup** is one locked file, `KeyXtend Backup.kxbox`, in each place you pick: a cloud folder, a USB stick or any folder. It updates by itself after each change, and a place that is gone waits and catches up. Your backup password is never stored, and without it the file cannot open, so a banner checks now and then that you still know it; the switch Memory checks on the backup page stops that.
  - **On a new computer,** an empty notebook offers the backups it finds, and Bring back also opens one from any folder. Your password brings the entries back.
  - **Import** reads a KeePass file with its password. Custom values start hidden, and a file that also needs a key file cannot open.
- **The selection strip:** select text in an app that tells its selection, and a strip of keys, as tall as a key, shows beside it without taking the focus.
  - A text box offers Copy, Cut, Paste and Translate, a page or other read-only text Copy and Translate, and a terminal Copy, Paste and Translate. A password box shows none.
  - A click in a text box, with something copied, shows Paste alone by the caret; it goes after 5 seconds, at a key or at a click.
  - **Translate** opens the translate site in your browser with the selected text, up to 1,000 characters cut at a whole word. The first time, it asks before any text goes to the site (Google Translate), and nothing is read before you click. With no language chosen yet, it first asks which one, offering your keyboard's languages; Translate into, in Settings, changes it.
- **Voice typing** (the key with the microphone): click it, speak, and click again. The words come after you stop, in the language the keyboard shows, and the voice bar shows the text it typed.
  - The speech models run on your PC, through transcribe.cpp. None comes with KeyXtend: the first click offers one to download, and asks for the folder that keeps it.
  - A dictation ends by itself after 10 minutes. Settings on the Voice panel can also end it at a silence, paste the text at once instead of typing it, or run a model on the graphics card (on Windows, once the card passed a check).
  - Compare lets each model write what you read aloud, and counts the words each got wrong.
  - **Cloud services** are off until you switch them on. You choose one from a list, or type an address of your own, and give your own key for it, free or paid.
- **Snip** (the key with the scissors): the screen stands still, and two clicks take a region of it, or one click a window or the whole screen.
  - A strip under the picture copies, edits or saves it. The editor draws, writes, numbers, covers and crops with clicks alone.
  - On Windows it also records a video of a region or a screen, up to 30 minutes at first. The microphone and the computer's sound are off until you switch them on, and the strip plays the video or makes it two or four times as fast.
  - Nothing is kept unless you copy or save it.
- **Settings** (the key with two small sliders, or Settings in the tray menu): one window in the keyboard's language, with a section per part of KeyXtend down its side.
  - Each page shows five rows at a time with arrows to turn pages. −/+ steppers, switches and choices change a value, and the change applies after a short pause.
  - Look picks the theme from cards that show it; Sounds and effects switches each sound, the hold ring, the pointer badge and the tips.
  - Sub-pages arrange the shortcuts, hide parts of the keyboard, list the apps that need real key presses and the email endings, and pick Translate's language.
  - Features and system turns the start at sign-in on or off, switches whole features, says why one is off or failed and offers Try again, and Open my settings folder shows the settings file. Its About page tells the version, the maker and the licence, and opens the website and the page for problems.
  - Settings is the one KeyXtend window that takes the focus; when it closes, the focus goes back to the app you last typed in.
- **New versions:** the first start asks if KeyXtend may look for new versions. With a yes, it reads one small file from its page on GitHub once a week, or sooner if the last try failed, and shows a banner when a newer version is out; its button opens the download page. It never downloads or installs anything, and the About page has the switch and Look now.
- **The top bar:** the sun or moon switches light and dark, and the lens buttons and S, M, L change the size. Click the grip, move, then click to place the keyboard; the corner resizes it the same way.
- **− and ×:** − shrinks the keyboard to a bubble, and × hides it. A click on the tray icon opens a menu that shows it again or quits; Windows 11 may keep a new tray icon under the ^ arrow until you pin it.
- **Settings in the taskbar:** the open window has a button of its own there. Pin it, and the pin opens Settings whenever you like, as `keyxtend --settings` does.
- **Starting KeyXtend again** shows the running keyboard, and `keyxtend --quit` ends it. If the keyboard ever hangs, start it again: after about ten seconds with no answer, the new start ends the old one and takes its place. When KeyXtend cannot start at all, Windows shows a message that says so and where its own on-screen keyboard is.
- **Screen readers:** Windows' Narrator reads the keys and the rows of Settings by name. An installed NVDA was not tried yet. A portable one cannot read a KeyXtend with full powers.
- **No scrolling, dragging or right-click in its own windows** ([ADR-0008](adr/0008-paged-no-scroll-ui.md)): lists turn page by page, numbers have −/+ steppers instead of sliders, and the keyboard's own arrow keys drive every panel.

## The settings file

Settings changes nearly everything you may want to change. It writes `settings.toml`, a plain text file with a section per part, which you can also edit by hand while KeyXtend is closed. Many finer values stand in the file alone. These are the ones you may want:

| Section | Key | What it does |
|---|---|---|
| `[keyboard]` | `modifiers = "stay"` | Keeps Shift, Ctrl, Alt, AltGr and Win held until you click them again, instead of for one key or click. |
| `[keyboard]` | `shortcut_pages` | The shortcuts' pages by shortcut id, at most 6. A page holds 13 shortcuts, or 14 when it is the only one, and an id your system does not know is skipped. Settings changes their order alone. |
| `[ui]` | `reduced_motion = true` | Turns every animation off but the ring of a hold. |
| `[ui]` | `follow_accent = true` | In the look Native Adaptive, Enter and the keys that are on take your system's accent colour. |
| `[ui]` | `language` | `"en"`, `"fr"` or `"ar"` keeps the keyboard's own words in that language; `"auto"` follows the layout in front. |
| `[clipboard]` | `skip_apps = ["app.exe"]` | The programs whose copies are never kept, by file name. It has no effect on Linux with Wayland, which does not tell which program copied. |
| `[selection]` | `look` | What the strip's keys show: `"both"`, `"icons"` or `"words"`. |
| `[selection]` | `translate_chars` | The most characters Translate sends: 1,000 at first, 50 to 5,000. |
| `[scroll]` | `tick_ms`, `check_ms`, `read_ms`, `edge_px` | How the scroll pad finds, reads and moves what it scrolls. |

- **The scroll pad's rows in Settings** are `slow = 3` and `fast = 10` lines a second (1 to 60, fast above slow), `limit_s = 120` seconds (0 for no limit, else 10 to 1800), `stop_at_end` and `stop_on_press`.
- **The strip's rows** are a switch for each key, `caret_paste`, `caret_s = 5`, `minimised`, `translate_to` and `translate_site`.
- **Every other key** stands in the `defaults.toml` of its part, with its meaning in one line: [appearance and sounds](../crates/kx-ui/defaults.toml), [keyboard](../crates/kx-mod-keyboard/defaults.toml), [languages](../crates/kx-mod-layouts/defaults.toml), [mouse assist](../crates/kx-mod-mouse/defaults.toml), [scroll pad](../crates/kx-mod-scroll/defaults.toml), [word suggestions](../crates/kx-mod-predict/defaults.toml), [clipboard history](../crates/kx-mod-clipboard/defaults.toml), [Quick-fill](../crates/kx-mod-vault/defaults.toml), [selection strip](../crates/kx-mod-selection/defaults.toml), [voice typing](../crates/kx-mod-voice/defaults.toml), [Snip](../crates/kx-mod-snip/defaults.toml), [new versions](../crates/kx-mod-news/defaults.toml) and [the program itself](../crates/kx-kernel/defaults.toml).

How the file is kept:

- **Only your changes are saved.** A setting you never changed follows the program's newest default.
- **A damaged file is repaired, and you are told.** A bad value goes back to its default on its own. If the whole file is unreadable, it is set aside as `settings.broken.toml` and your last good copy, `settings.previous.toml`, comes back.
- **Comments you type into the file are not kept.** The program writes the whole file again each time it saves, under one first line saying a value out of its range is put back to its default.

## Where your things are kept

Open my settings folder, under Features and system in Settings, shows the folder.

- **Installed on Windows:** `%LocalAppData%\KeyXtend`, in your own user folder.
- **Installed on Linux:** `~/.local/share/KeyXtend`.
- **The portable folder:** in the `data` folder beside the program. Settings travel with it on a USB stick. What is sealed (below) opens only in the account, on the PC, that wrote it.

In that folder:

| What | Where | How |
|---|---|---|
| Settings | `settings.toml` | Plain text. |
| The log | `logs` | This run and the one before. It is small and never holds what you type, your clipboard or your passwords. |
| Learned words and emails | `words` | Sealed, under a key the system keeps for your account. |
| The clipboard history | `clipboard` | Sealed, one folder per day. At first it keeps 7 days (video and sound files 1 day), at most 1,000 entries and 1 GB; Open folder in the panel shows it. |
| Quick-fill's notebook | `quickfill` | Sealed, under a key of its own. Copied to another PC or account, those files open nothing. |
| Dictated texts and the keys of cloud services | `voice` | Sealed. It keeps the last 50 texts and the pinned ones; your voice only if you switch that on. |
| On Linux with Wayland, the pass by which your desktop lets KeyXtend type without asking again | `wayland-token` | Plain, but only your account can read it, and each works once. |
| Snips you saved without picking another folder | `snips` | Plain pictures and videos. A video you copied but did not save stays there for a day at first. |

- **Elsewhere, where you put them:** Quick-fill's backups and the voice models.
- **On Linux,** while the system's key store is missing or locked, a key file in the data folder stands in, so a copy of that whole folder can be opened elsewhere ([SECURITY.md](../SECURITY.md#what-we-promise)).
- **Started from inside another app,** such as an AI assistant's tools, Windows would hide what KeyXtend saves in that app's own folder. So that run saves nothing, keeps Quick-fill off and says so on a banner; start it from the Start menu instead. A later normal run offers to delete any hidden copy an older run left.
- **None of this is sent anywhere by itself.** What can leave your PC, and after which yes or click, is listed in [SECURITY.md](../SECURITY.md#what-leaves-your-pc).

## Memory and start

Our limits for version 1 are, on Windows, a start within 0.8 seconds and 130 MB of memory at rest ([ADR-0070](adr/0070-v1-budgets-from-p13s-live-runs.md)); on Linux, 1 second and 150 MB ([ADR-0096](adr/0096-linux-has-its-own-start-and-memory-limits.md)); on both, at most 0.5 % of one processor core at rest.

What was measured, by our own tool:

- **On Windows** the last measurements, made with version 0.9 on one PC, stayed within the limits ([report](test-reports/2026-12-06-p13-settings.md)).
- **On Linux,** in virtual PCs, the starts and the memory stayed within them too, but the first start after switching the PC on took 1 to 2.4 seconds, and one of the sessions once used 0.6 % at rest ([report](test-reports/2026-12-18-p15-linux-budgets.md)).

## Parts made by others

The `licenses` folder beside the program lists every part made by others, with its licence. The word packs (the `words` folder beside the program) are data shared under CC BY-SA 4.0 ([LICENSE.txt](../assets/words/LICENSE.txt)), and [CREDITS.txt](../assets/words/CREDITS.txt) credits every source.

## How it was designed

- The first design paper, kept as a record of why another on-screen keyboard was needed. It names ways of pointing that nobody has tried with KeyXtend yet: [accessible-keyboard-design.md](superpowers/specs/2026-09-26-accessible-keyboard-design.md).
- The first mock-up, kept as a record: [keyboard-style-lab.html](../design/keyboard-style-lab.html). Its licence notes are out of date; [LICENSE](../LICENSE) holds.
- What was built when: [FEATURES.md](FEATURES.md) and [WORKLOG.md](WORKLOG.md).
