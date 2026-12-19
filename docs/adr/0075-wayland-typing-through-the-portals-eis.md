# 75. Wayland typing through the portal's EIS

- **Date:** 2026-12-13
- **Status:** Accepted (owner, 2026-12-12, with P15's plan).

## Context

- On Wayland our windows go through XWayland (ADR-0074), but XTest from an X client reaches only X11 apps there, unless Xwayland forwards it through the remote desktop portal.
- Xwayland's forward keeps no restore token, so the system's permission dialog comes back after each idle spell [3]; an on-screen keyboard cannot live with that.
- GNOME 49 and later have no X11 session, so GNOME users are on Wayland (P15 t2's finding).
- The XDG RemoteDesktop portal lets an app ask once for keyboard control, keep a restore token (`persist_mode` 2), and send keys over EIS, the emulated-input protocol `ConnectToEIS` opens [1][2].

## Decision

1. **Route:** on a Wayland session, typing and shortcuts go through the RemoteDesktop portal: one session, keyboard device only, `ConnectToEIS`, then EIS key events. The X11 route (XTest) stays for X11 sessions.
2. **Asked once:** the session asks with `persist_mode` 2 at the keyboard's start, so the system's dialog shows when the keyboard opens, never mid-word. Its restore token is kept in the data folder, owner-only, and replaced at each start, as the portal's tokens are single use.
3. **Keys:** EIS sends evdev codes in the compositor's own keymap, which the EIS device hands us; the current layout comes from that keymap's group. A character the keymap cannot type is refused, as Wayland lets no client rebind a keycode.
4. **Refused or missing portal:** the keyboard still shows, types nothing, and logs why once; it never retries in a loop. A visible notice waits for the hands-on, which shows whether one is needed.
5. **Crates:** `ashpd` for the portal and `reis` for EIS, both pure Rust, each through `kx-licence-check`.

## Consequences

- One click on the system's "Allow" the first time, and again only if the token is lost or the user revokes it.
- Emoji and other characters outside the active layout do not type on Wayland in v1.
- Both are in xdg-desktop-portal 1.17, GNOME 45 and KDE Plasma 6.1.1 (restore across restarts) [4]; hands-on check in GNOME 50, GNOME 46 and KDE Plasma 6.6 Wayland (G16).
- Wayland tells no app which window is in front, so per-app key sets never match there, and a multi-part fill stops at its first Tab.

## Alternatives

- **XTest through Xwayland's portal forward:** asks again after each idle spell, and its keycodes follow the compositor's keymap anyway; refused.
- **`uinput`:** needs root or a udev rule, and types for every user of the machine; refused.
- **The virtual-keyboard Wayland protocol:** GNOME's compositor does not offer it to apps; refused.

## Sources

1. RemoteDesktop portal: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html
2. libei and EIS: https://gitlab.freedesktop.org/libinput/libei
3. Xwayland's portal option for XTest: https://gitlab.freedesktop.org/xorg/xserver/-/merge_requests/1170
4. xdg-desktop-portal 1.17 NEWS: https://github.com/flatpak/xdg-desktop-portal/blob/main/NEWS.md
