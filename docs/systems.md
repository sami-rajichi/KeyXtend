# What is different on each system

KeyXtend is one program from one code base. Windows comes first; this page says plainly what Linux and macOS do another way, or cannot do yet.

**How far each one is (2026-12-18):**

| System | State |
|---|---|
| Windows 11 | The reference: every feature. |
| Linux | Every feature but video recording. Checked in virtual PCs with GNOME and KDE, on X11 and Wayland, in English, French and Arabic; not yet on many real PCs. |
| macOS | Not released. It builds and passes live checks on GitHub's Macs, but nobody has used it by hand on a Mac yet. |

## Linux: the first start

- **Typing on Wayland asks once.** GNOME or KDE shows its own question before any app may type for you; say yes and let it remember. Each desktop asks by itself.
- **Right-click hold and Grab ask for the system's password once.** It is the password of your Linux account, asked by Linux itself, as the mouse is read from the kernel there. KeyXtend has no password of its own and never sees yours.
- **Saved data needs the system's key store.** A PC that signs in by itself often keeps it locked. A key file only your account can read then stands in, so whoever takes the disk could read that data.
  - Data sealed earlier, while the store was open, waits for it: a banner says so, with Try again.
- Your data is in `~/.local/share/KeyXtend`.

## Linux: what works another way

- **Typing on Wayland** uses only the keys of the layout in front, as Wayland lends no key to other characters; X11 types everything.
  - Accents go by their dead keys, and capitals such as É, Ç and À by Caps Lock, as a hand types them.
  - Voice typing pastes from the first character with no key, so English dictated over the Arabic layout arrives whole. It needs the clipboard history on; without it, the voice bar says the text is not complete and offers Copy.
  - A suggestion with such a character, like "cœur" on the French layout, is not typed, and a banner says why.
  - No key there: French œ, Œ, …, –, — and the no-break spaces; US English é, curly quotes, …, – and —; Arabic curly quotes.
- **Copy and Paste in a terminal** send the terminal's own keys, Ctrl+Shift+C and Ctrl+Shift+V, as Ctrl+C would stop a running program. On GNOME with the Arabic layout they are Ctrl+Insert and Ctrl+Shift+Insert. KeyXtend knows GNOME's and KDE's terminals, while word suggestions or voice typing is on. In a terminal that tells screen readers nothing, such as kitty or Alacritty, press its own keys.
- **Shortcuts with Shift and a letter in Arabic, on GNOME:** its newer apps ignore them there, from a real keyboard too. KeyXtend sends Redo as Ctrl+Y instead; "Reopen closed tab" still does nothing in those apps, though browsers take it.
- **Right-click hold and Grab** work with mice and tablets. One device may move the pointer while another clicks, as long as the system counts both as mice. A touchpad stays the desktop's, so with a touchpad alone KeyXtend says it found no mouse. When you switch to another user of the PC, KeyXtend lets go of the mouse at once, so that user's clicks stay theirs.
- **The selection strip** sits above the keyboard for apps that do not tell where their text is: Wayland's own apps, and GTK 4 apps and KWrite on X11. Paste after a click in a text box sits there too, once Right-click hold or Grab was allowed, as KeyXtend hears your clicks only then. In GNOME's newer apps a letter from a real keyboard leaves that Paste up for its few seconds, as they tell a typed letter only together with its text, which KeyXtend does not ask for.
- **Snip on Wayland** asks for the desktop's permission once, and takes a region or the screen, but cannot pick a window.
- **Voice typing** runs on the processor alone, so it is slower than on a PC that uses its graphics card.
- **Sounds** are the same as on Windows, under the system's "System Sounds" volume.
- **Memory and start:** up to 150 MB and 1 second, against 130 MB and 0.8 second on Windows.

## Linux: what is missing

- Video recording.
- A real keyboard's Esc does not close Snip or drop a Grab; the Esc key and the buttons of KeyXtend do.
- The see-through look of the keyboard's plate: it is solid.
- The scroll pad cannot know that a page has ended, so it goes on until you stop it, or until two minutes after your last tap.
- A proxy for voice downloads and cloud voice.
- Settings leaves out the rows of what is missing.

## Linux: what the desktop decides

- **GNOME** hides every app's windows in Activities, so the keyboard is gone there; a click outside brings it back.
- **GNOME's own password window** takes all input, so no app's keyboard types there.
- **GNOME's tray** may need a double click on our icon, and plain GNOME has no tray; Settings has a Quit row for that.
- **GNOME on Wayland** opens its emoji list only from a layout with a "." or ";" key of its own, so switch from Arabic to English or French first.
- **GNOME** has no shortcut for the clipboard history; use the clip key.
- **KDE** tells running programs no new scale. After you change it, KeyXtend stays whole and sharp at its old size; quit it and start it again for the new one. GNOME changes it at once.

## macOS: what is built so far

- Typing, the language key, shortcuts, the scroll pad, the power window, the clipboard history, word suggestions and Quick-fill.
- It needs the Accessibility permission, which macOS asks for at the first start.
- Not offered yet: Right-click hold and Grab, the selection strip, voice typing, Snip and sounds. Each joins after a check by hand on a real Mac.
