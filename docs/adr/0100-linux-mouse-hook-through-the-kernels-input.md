# 100. Linux's mouse hook grabs each mouse and speaks through a copy

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's Linux checks. Brings ADR-0027's hook to Linux on X11 and Wayland alike.

## Context

- The mouse module's engine must decide each press before the desktop sees it, and drop or replay it (ADR-0027). Windows gives low-level hooks; Linux has no such call.
- X11's XInput 2 can watch but not drop a press, and Wayland lets no app see or change another app's input at all.
- The kernel can: a program may grab a mouse (`EVIOCGRAB`), so only it reads that mouse, and make a copy of it through `uinput` that the desktop takes as a real mouse.
- Both need the system's leave: a mouse and `/dev/uinput` belong to the administrator. A udev rule with `TAG+="uaccess"` gives them to the signed-in user, as Steam's rule does for game pads.

## Decision

1. **Grab and copy:** each device that points (a left button, two moving or placing axes, no finger tool, not one of our copies), as the system lists it before it is opened, is grabbed and spoken through a copy with its name plus a mark, its ids and abilities, and the engine's keys (Esc and the modifiers).
2. **The engine decides each move and press** on the hook's thread; what it lets pass goes on through the copy as it came, behind its acts. Our copies are never grabbed, so our own input never comes back.
3. **Where the pointer is:** a tablet's axes are scaled onto the screens; a mouse's steps are summed, and at each press the X server's place is taken while the pointer is over an X11 window and no move waits to reach it; the screens' DPI is read between batches, never at a press. The X server also tells whether the press is on one of our windows.
4. **A guard:** when the thread works on one batch longer than the table allows, every mouse goes back to the system and the run ends, so a stuck hook never holds the pointer.
5. **One-time setup:** while the rule is missing, a mouse key's start asks for it through the system's own password window (`pkexec`), which writes `/etc/udev/rules.d/70-keyxtend-input.rules` and has udev apply it. The rule never covers keyboards or touchpads. The notice says it is the computer's password, as KeyXtend has none (owner, 2026-12-18).

## Consequences

- The mouse module works on X11 and Wayland, GNOME and KDE, after one password.
- Once set up, the hook also runs while the chips want to hear presses, as on Windows, so every mouse then passes through KeyXtend; quitting gives them back at once.
- The engine never hears a physical Esc key on Linux, as keyboards are never grabbed.
- On Wayland, with a mouse that steps, the ring and the badge may sit a little off while the pointer is over another app's window, as only X11 windows tell the place; a press on our windows is always placed right.
- A replayed press on a mouse that steps goes through the desktop's pointer speed, so it may land a pixel or two off its first place; a tablet lands exactly.
- What follows a press the hook makes waits `press_gap_ms` (80 ms): GTK on GNOME's Wayland took a press that a move followed within 50 ms for one made where the move went, so a drag the hold mode started began a few pixels late. Each press it makes starts its own wait.
- When the kernel drops events, the hook asks it which buttons are still down and lets go of the others, so no button stays held.
- The setup is the one program the product starts itself outside the worker's spawner, which forbids gaining rights; tidy F4 allows that single file by name (`spawn_allowed`).
- Any program of the signed-in user may then open mice and make input devices; keyboards stay closed.

## Alternatives

- **XInput 2 alone:** sees presses but cannot drop them, and works only for X11 windows on Wayland; refused.
- **A compositor plug-in for GNOME and one for KDE:** two moving targets, and neither can be installed for the user alone; refused.
- **Asking the user to join the `input` group:** opens keyboards too, so any program could read what is typed; refused.
