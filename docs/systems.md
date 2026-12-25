# What is different on each system

KeyXtend is one program from one code base. Windows comes first; this page says plainly what Linux and macOS do another way, or cannot do yet.

**How far each one is (2026-12-24):**

| System | State |
|---|---|
| Windows 11 | The reference: every feature, on PCs with an Intel or AMD processor. On a Windows "N" edition, video needs Microsoft's free Media Feature Pack. The installer refuses ARM processors. It lets Windows 10 in from version 1809 on, but nobody has tried KeyXtend there. |
| Linux | Every feature but video recording, and no pictures of the screen on GNOME with Wayland. Checked in virtual PCs with GNOME and KDE, on X11 and Wayland, in English, French and Arabic; not on a real PC yet. |
| macOS | Not released. It builds and passes live checks on GitHub's Macs, but nobody has used it by hand on a Mac yet. |

## Which Linux it runs on

KeyXtend needs a 64-bit Intel or AMD processor and a Linux whose C library (glibc) is 2.35 or later: Ubuntu 22.04, Debian 12, Fedora 43, today's Arch, or newer. Linux Mint 21 should work too, as it is made from Ubuntu 22.04, but nobody has tried it yet.

- **Tested by hand:** Ubuntu's GNOME and KDE, in virtual PCs.
- **Checked by a program:** on Ubuntu 22.04, Debian 12 and 13, Fedora 43 and Arch, KeyXtend starts, shows the keyboard and quits. Nobody has typed with it there yet.
- **Older ones** such as Ubuntu 20.04 and Debian 11 cannot start it, as Qt, which draws our windows, needs a newer system.
- **One small library may be missing,** `libxkbcommon-x11`: a Fedora put together by hand and some Xfce desktops lack it. The `.deb` brings it; the one command below names it, and you add it with your system's own installer. KeyXtend carries the other small libraries that some desktops lack.

## Linux: installing and removing it

- **On each Linux that KeyXtend runs on** you can copy one line from KeyXtend's website, paste it into a terminal and press Enter. It downloads KeyXtend, checks the file, installs it and says each step in English, French or Arabic.
  - On Ubuntu and Debian it installs the same `.deb` as below, for everyone, and your computer asks for your password before the download, and once more if the download took long. Without a keyboard, first open the desktop's own one, as below.
  - On Fedora, Arch and others KeyXtend goes into your own folder, `~/.local/opt/keyxtend`: only you get it there, and no password is needed. On Ubuntu and Debian it goes there too when the password is refused, or when you add ` --folder` to the end of the line.
  - **To update,** use the same line again. A KeyXtend that is running stays as it is, as below. If the package takes the place of your own folder's copy, quit KeyXtend and start it again: its files have moved, so a feature you have not used since the start may not open.
  - **It needs no `sudo` in front:** it asks for the password itself. On a Debian without `sudo` it says what the administrator has to type.
  - **On a bad connection** a download that is cut goes on by itself where it stopped, a few times.
  - **If it stops halfway,** even by a power cut, run the same line again. In your own folder the copy you had stays or comes back, unless you were removing it.
    - On Ubuntu and Debian a power cut during the install can leave the system's own installer in the middle of its work. It then asks for one command first: type `sudo dpkg --configure -a`, then run the same line again.
  - **To remove it,** the last lines of an install say what to type. In your own folder that is `sh ~/.local/opt/keyxtend/install.sh --remove`, which needs no internet. The keyboard goes last, and your data stays.
  - This was checked by a program on Fedora 43, Arch, Debian 12, Debian 13 and Ubuntu 22.04. Nobody has used it by hand yet.
  - To paste into a terminal, right-click in it and click Paste, or press Shift+Ctrl+V.
- **On Ubuntu and Debian** you download one file, `KeyXtend-<version>-amd64.deb`. In a terminal, `sudo apt install ./KeyXtend-<version>-amd64.deb` installs it and asks for your computer's password. This way was checked on Ubuntu 22.04, Debian 12 and Debian 13.
  - On Ubuntu 24.04 a double-click on the file in Files opens it in App Center. It says "Potentially unsafe" and "Unknown publisher", as it does for every package from outside Ubuntu. Click Install, click Install again, then type your computer's password.
  - **If App Center says "Something went wrong",** close it and open the file again. Its later versions no longer do that.
  - **Without a keyboard, first turn on the desktop's own one** for that password: in Ubuntu's Settings, open Accessibility, Typing, and turn on Screen Keyboard.
  - Other systems should open their own app store or package installer; nobody has tried that yet.
  - Linux Mint should take the same file; nobody has tried that yet either.
- **It brings what it needs,** also `libxcb-cursor`, and the right to read the mouse for Right-click hold and Grab, so KeyXtend asks for no password later.
- **The first time, start KeyXtend from the apps menu.** After that it starts by itself when anyone signs in to this PC; the switch in Settings turns that off for you alone.
- **An update** is the next version's file, installed the same way. A KeyXtend that is running stays as it is, so you are never without a keyboard. The new version starts at your next sign-in. To have it sooner, click Quit KeyXtend under Features and system in its Settings, then start it again: a start alone only shows the one that runs. Until then a feature you have not used since the start may not open.
  - **App Center from before the end of October 2026 cannot update from a file:** its button stays grey and says "Installed". Bring App Center itself up to date first, with Update all on its page Manage, or use the one line above.
- **To remove it,** type `sudo apt remove keyxtend` in a terminal. The App Center of December 2026 cannot remove it; its next version gets an Uninstall button for that. The keyboard goes last, so keep another way to type at hand, such as the desktop's own on-screen keyboard.
- **Your data stays** when you remove it, in `~/.local/share/KeyXtend`: settings, clipboard history, Quick-fill, learned words and the snips you saved without picking another folder. To delete it too, delete that folder in the file manager, once you moved the snips you want to keep.
  - `.local` is hidden: in Ubuntu's Files, open the menu with three lines and tick Show Hidden Files.
  - The key that locks your saved data stays in the system's password store, which Passwords and Keys shows as "KeyXtend data key". Delete it only with the data, as nothing opens the data without it.
  - If you ever turned the start off on the desktop's own page of start-up programs, that choice stays in `~/.config/autostart/keyxtend.desktop`, which then starts nothing.

## Starting when you sign in

KeyXtend starts when you sign in to your computer. The first switch under Features and system in its Settings turns that off and on.

- **Windows:** the installer sets it up for everyone who uses the PC, unless you untick it there. The portable version starts by itself only after you turn the switch on.
- **Linux:** the package sets it up for everyone, through the desktop's list of start-up programs. GNOME and KDE read it; a bare window manager may not. In your own folder, KeyXtend adds itself at its very first start. If you remove it, keep your data and install it there again, turn the switch on yourself.
- **macOS:** there is no installer, so KeyXtend adds itself at its very first start, and macOS tells you so. It needs macOS 13 or later and the app in its bundle; elsewhere Settings leaves the switch out.
- **Each system has its own page for this too:** Windows' Startup apps, the desktop's start-up programs, and Login Items on a Mac. What you turn off there stays off until you turn it on there; Settings then says where.

## Above the Start menu: Windows' full powers

- **Windows:** only a copy installed with "Yes, full powers" stays above the Start menu and types into apps run as administrator. A copy installed the simple way, or a portable one, says so in a banner at each start, with how to add them; "Don't show again" turns it off, and Settings, Features and system, Advanced, turns it on again.
- **Run as administrator:** a copy the simple way started like this can type into apps run as administrator, yet still shows the banner.
- **Linux and macOS** have no such powers, so no banner shows and the switch is left out.

## Windows: installing without questions

`/VERYSILENT` installs the simple way, and `/FULLPOWERS` adds full powers; an update without questions keeps the last answer. No switch goes back to the simple way: run the installer with its pages, or remove KeyXtend and install it again without `/FULLPOWERS`. The folder is fixed: an install that names another one with `/DIR=` writes nothing and ends with exit code 50.

- With `/SUPPRESSMSGBOXES`, the installer closes a running KeyXtend and a removal keeps your data.
- Add `/NORESTART` to a removal without questions: when a file is still in use, a very silent removal would otherwise restart the PC without asking.

## Linux: the first start

- **Typing on Wayland asks once.** GNOME or KDE shows its own question before any app may type for you; say yes and let it remember. Each desktop asks by itself. On Ubuntu 24.04, start KeyXtend from its own icon. If you open KeyXtend Settings while KeyXtend is not running, GNOME asks again, and once more at the next sign-in.
- **Right-click hold and Grab ask for the system's password once,** unless the `.deb` brought KeyXtend, whose install already took care of it. It is the password of your Linux account, asked by Linux itself, as the mouse is read from the kernel there. KeyXtend has no password of its own and never sees yours.
- **Saved data needs the system's key store.** A PC that signs in by itself often keeps it locked. A key file only your account can read then stands in, so whoever takes the disk could read that data.
  - Data sealed earlier, while the store was open, waits for it: a banner says so, with Try again.
- Your data is in `~/.local/share/KeyXtend`.

## Linux: what works another way

- **Typing on Wayland** uses only the keys of the layout in front, as Wayland lends no key to other characters; X11 types everything.
  - Accents go by their dead keys, and capitals such as É, Ç and À by Caps Lock, as a hand types them.
  - Voice typing pastes from the first character with no key, so English dictated over the Arabic layout arrives whole. It needs the clipboard history on; without it, the voice bar says the text is not complete and offers Copy.
  - A suggestion with such a character, like "cœur" on the French layout, is not typed, and a banner says why.
  - A Quick-fill value with such a character is not typed at all, and Quick-fill says that the fill did not finish.
  - No key there: French œ, Œ, …, –, — and the no-break spaces; US English é, curly quotes, …, – and —; Arabic curly quotes.
- **Quick-fill's Both on Wayland** types the user name and moves to the next box, then stops and says that the fill did not finish, as Wayland does not tell KeyXtend whether the same app is still in front. Click Password next. On X11 Both types the two.
- **Follow an app's clear** is not among the clipboard history's rows in Settings on Linux, as KeyXtend does not learn there which app cleared the clipboard; the copy stays in the history.
- **Switch app** goes straight to the last app you used; on Windows it shows the open apps, and you click one.
- **Copy and Paste in a terminal** send the terminal's own keys, Ctrl+Shift+C and Ctrl+Shift+V, as Ctrl+C would stop a running program. On GNOME with the Arabic layout they are Ctrl+Insert and Ctrl+Shift+Insert. KeyXtend knows GNOME's and KDE's terminals, while word suggestions or voice typing is on. In a terminal that tells screen readers nothing, such as kitty or Alacritty, press its own keys.
- **Shortcuts with Shift and a letter in Arabic, on GNOME:** its newer apps ignore them there, from a real keyboard too. KeyXtend sends Redo as Ctrl+Y instead; "Reopen closed tab" still does nothing in those apps, though browsers take it.
- **Right-click hold and Grab** need a mouse, or a pointer that the system counts as one; a drawing tablet's pen does not count. One device may move the pointer while another clicks, as long as the system counts both as mice. A touchpad stays the desktop's, so with a touchpad alone KeyXtend says that it found no mouse and asks you to connect one. When you switch to another user of the PC, KeyXtend lets go of the mouse at once, so that user's clicks stay theirs.
- **The selection strip** sits above the keyboard for apps that do not tell where their text is: Wayland's own apps, and GTK 4 apps and KWrite on X11. Paste after a click in a text box sits there too, once Right-click hold or Grab was allowed, as KeyXtend hears your clicks only then. In GNOME's newer apps a letter from a real keyboard leaves that Paste up for its few seconds, as they tell a typed letter only together with its text, which KeyXtend does not ask for.
- **Snip on Wayland** asks for the desktop's permission once, and takes a region or the screen, but cannot pick a window.
  - **On GNOME it does not work.** GNOME lets only the app in front ask for pictures of the screen, and KeyXtend is never in front, so Snip only says "The system didn't let Snip capture the screen." When no app is open, the keyboard can stay away for half a minute first.
  - GNOME's own tool takes pictures there: open the menu at the top right of the screen and click its camera button.
- **The look for new versions** rests for a day after each try, and only the time the PC is awake counts. So after a look that could not read the page, a PC that sleeps a lot tries again some days later, where Windows tries the next day. Look now, or a new start of KeyXtend, tries at once.
- **A button's name and its light on Wayland** go after about 5 seconds under a pointer that lies still, as some Wayland desktops never tell KeyXtend that the pointer left. They come back when it moves; a click works all the same. The voice bar and Snip's editor keep theirs, as the pointer does more than show a name there. On such desktops the voice bar can also stay open after the pointer left, until it comes back to KeyXtend or you click Close.
- **Voice typing** runs on the processor alone, so it is slower than on a PC that uses its graphics card.
- **Sounds** are the same as on Windows, under the system's "System Sounds" volume.
- **Memory and start:** the limits are higher than on Windows, and the first start after switching the PC on takes longer. [KeyXtend in detail](details.md#memory-and-start) has the numbers.

## Linux: what is missing

- Video recording.
- A real keyboard's Esc does not close Snip or drop a Grab; the Esc key and the buttons of KeyXtend do.
- The see-through look of the keyboard's plate: it is solid.
- The scroll pad cannot know that a page has ended, so it goes on until you stop it, or until two minutes after your last tap.
- A proxy for voice downloads, cloud voice and the look for new versions.
- Settings leaves out the rows of what is missing.

## Linux: what the desktop decides

- **GNOME** hides every app's windows in Activities, so the keyboard is gone there; a click outside brings it back.
- **GNOME's own password window** takes all input, so no app's keyboard types there.
- **GNOME's tray** may need a double click on our icon, and plain GNOME has no tray; Settings has a Quit row for that.
- **GNOME on Wayland** opens its emoji list only from a layout with a "." or ";" key of its own, so switch from Arabic to English or French first.
- **GNOME on Wayland gives an open right-click menu every key,** so no key of KeyXtend answers until it closes, Esc neither. A click beside the menu closes it. It is the same after a click with a real mouse's right button; on KDE every key works then.
- KeyXtend knows a shortcut for the clipboard history, and one that shows the desktop, **on KDE only**. Elsewhere use the clip key; Show desktop is missing among KeyXtend's shortcuts. Lock screen and System monitor are there on GNOME and KDE only.
- **KDE** tells running programs no new scale. After you change it, KeyXtend stays whole and sharp at its old size, and a banner says so with a Quit button; start it again for the new one. GNOME changes it at once.

## Settings, a small program of its own

The keyboard never stands in the taskbar. The open Settings window does, as "KeyXtend Settings", with the app's icon and a small gear.

- **Windows:** it has a group of its own. Pin its button, and the pin opens Settings later, starting KeyXtend if it is not running.
- **Linux:** the desktop knows it by its own entry, `keyxtend-settings`, beside the app's, so it too can be found by name and pinned. Without the installed entry, the window keeps its name and icon.
- **macOS:** the icon stands in the Dock while Settings is open, and goes when it closes. Only the picture is Settings' own: the Dock's label stays the app's name, KeyXtend. It is built, but nobody has seen it on a Mac yet.

`keyxtend --settings` opens it from a command or a shortcut of your own.

## macOS: what is built so far

- Typing, the language key, shortcuts, the scroll pad, the power window, the clipboard history, word suggestions, Quick-fill and the look for new versions.
- The look for new versions rests as on Linux: after a look that could not read the page, a Mac that sleeps a lot tries again some days later.
- It needs the Accessibility permission, which macOS asks for at the first start.
- Not offered yet: Right-click hold and Grab, the selection strip, voice typing, Snip and sounds. Each joins after a check by hand on a real Mac.
