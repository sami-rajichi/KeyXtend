# Platform notes

Moved from [ARCHITECTURE.md](../../ARCHITECTURE.md), which keeps the overview, the code map and the invariants.

| Concern | Windows (v1) | macOS (unreleased) | Linux (P15) |
|---|---|---|---|
| Top-most, no focus | uiAccess + `WS_EX_NOACTIVATE/TOPMOST/TOOLWINDOW` (guarded) | Qt `Tool` windows are non-activating `NSPanel`s | Unmanaged X11 windows, through XWayland on Wayland (ADR-0074, ADR-0080), in one order of our own (ADR-0092); GNOME hides them in Activities |
| Type | `SendInput` Unicode + VK | `CGEventPost` (Accessibility permission) | X11 XTest; Wayland RemoteDesktop portal / libei (asks the user once) |
| Mouse hook | `WH_MOUSE_LL` | `CGEventTap` | X11 XInput2; GNOME Wayland has no global hook, so we switch on GNOME's own "simulated secondary click" |
| Scroll | Wheel deltas posted, or `SendInput` while the pointer is on the target; UIA reads the box and end, and steps as the fallback (ADR-0029) | A trip of the pointer posted with Core Graphics, to the place it last had over another app | A trip of the pointer to the target and back (ADR-0083): `XTest` on X11, the portal's EIS pointer on Wayland |
| Secrets | DPAPI, tied to the signed-in account; no prompt (ADR-0010, ADR-0038) | One item of the login keychain (ADR-0087) | Secret Service |
| Focused box (P7) | UI Automation focus handler, called on UI Automation's threads; reads on the watch's COM thread; kinds from `field.toml` | Accessibility (`AXUIElement`, ADR-0088), the caret's moves too (ADR-0094) | AT-SPI (ADR-0086), the caret's moves too (ADR-0094) |
| Word packs (P7) | A read-shared file, mapped `PAGE_READONLY` | A read-only `mmap` (`UnixWordPacks`); a pack is replaced whole, by a rename | The same as macOS |
| Clipboard (P8) | `AddClipboardFormatListener` on a message-only window, markers from `clip.toml`; Open folder through the running Explorer | `NSPasteboard`'s change count, polled (ADR-0090); Finder | X11's `CLIPBOARD` through XFixes on both systems (ADR-0084); the file manager through the OpenURI portal |
| Backup places (P9) | Cloud folders from `places.toml`, `DRIVE_REMOVABLE` drives and the folder list; a temp file, then a rename, by rules every system shares (`kx_platform::places`) | The home folder, the disks in `/Volumes` and the cloud apps' folders | The home folder, sticks and disks from the kernel's list of mounts, and the cloud apps' own folders |
| Selection (P10) | UI Automation focus and text-selection events, line boxes with no text; the link through the running Explorer's `ShellExecute` | Accessibility (`AXSelectedTextRange`, `AXBoundsForRange`) (P15) | AT-SPI (`Text.GetSelection`, `GetRangeExtents`) (P15) |
| Hidden run (P9) | A probe file looked for in each package's `LocalCache\Local`, from `redirect.toml` | None known; P15 checks the App Sandbox | None known |
| Power dialog | `Shell.Application.ShutdownWindows` | loginwindow prompt | GNOME's or KDE's own dialog over D-Bus (`power.toml`) |
| Shortcuts | `SendInput` from `shortcuts.toml`; Lock PC by `LockWorkStation` (ADR-0031) | Apple's own shortcuts through Core Graphics | Each desktop's from `shortcuts.toml`, through `XTest` or the portal's EIS |
| Speech (P11) | The worker's `voice` job: the microphone through `cpal` (WASAPI), and `transcribe.cpp` with its processor parts and Vulkan card part loaded from the worker's own folder (ADR-0044) | The same jobs; the card part is Metal (P15) | The same jobs; the card part is Vulkan (P15) |
| Session lock and sleep (P11) | A hidden window on its own thread hears `WM_WTSSESSION_CHANGE` and `WM_POWERBROADCAST`, mapped by `session.toml` | Its own lock and sleep signals (P15) | Its own lock and sleep signals (P15) |
| Models folder (P11) | The fixed drives `places.toml` lists, a new folder made with protected rights in one step, SHA-256 by CNG, and Open through the running Explorer's `explore` verb (ADR-0046) | Its own file manager, under the same checks (P15) | Its own file manager, under the same checks (P15) |
| Cloud speech (P11) | The worker's `speech-net` job: an HTTPS POST through WinHTTP (`kx-platform-net`), no redirect followed, each reply capped (ADR-0047) | The same job; its own HTTPS stack under the same rules (P15) | The same job; its own HTTPS stack under the same rules (P15) |
| Snip (P12) | The app freezes the screens through GDI and shields our windows with `WDA_EXCLUDEFROMCAPTURE`; the worker's `record` job films with Graphics Capture into Media Foundation, and its `pick` job shows the system's dialogs (ADR-0056) | The same four ports with the system's own capture, encoder and dialogs (P15) | The X server's pixels on X11, the Screenshot portal's on Wayland, and the portal's own dialogs (ADR-0089); our windows hide for the capture, and no video yet |
