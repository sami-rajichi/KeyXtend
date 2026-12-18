# P15 — Linux budgets (2026-12-18)

- **What:** `kx-gates g8 linux` against ADR-0070's limits in `[g8]`: start 800 ms, memory 130 MB, commit 170 MB, idle CPU 0.5 % of a core.
- **Where:** the two VirtualBox test PCs, 4 cores of a Ryzen 7 7735HS, 1280 × 800, no graphics chip, so Mesa draws in software (llvmpipe). Release build of `feat/P15-linux-macos`, with one shared OpenGL device (ADR-0095).
- **How:** the gate runs in the desktop session as a user service, as the keyboard starts, and ends each copy with `--quit`.
  - Start: from the launch to the map of the first window that takes clicks, the keyboard (its shadow and the tray icon's painter take none).
  - Memory: the pages the process made (`Anonymous` in `smaps_rollup`) 10 s after the keyboard showed, as Windows' private working set; program code read from disk is left out, as Windows leaves out DLL pages.
  - Commit: memory plus swapped pages; Linux reserves no commit per process, so it equals memory unless the PC swaps.
  - Idle CPU: user and system time over 10 s, after 3 s of rest.

## Readings

| Session | Start, warm (ms) | Memory (MB) | Commit (MB) | Idle CPU (%) |
|---|---|---|---|---|
| KDE Plasma 6.6, Wayland (Ubuntu 26.04) | 713–802 | 131–133 | 131–133 | 0.40–0.50 |
| KDE Plasma 6.6, X11 | 734–865 | 129–132 | 129–132 | 0.20 |
| GNOME 46, Wayland (Ubuntu 24.04) | 579–631 | 139 | 139 | 0.20–0.60 |
| GNOME 46, Xorg | 673–727 | 137–138 | 137–138 | 0.16–0.20 |

- The first start after a boot read 1.0–2.4 s, as the files were not yet cached.
- Before ADR-0095, with one OpenGL context per window, KDE on Wayland read 192–194 MB, 838–876 ms and 0.40–0.50 %.
- At idle, the main thread used 30 ms and the D-Bus thread 20 ms over 20 s in KDE on Wayland.

## Outcome

- Commit passes everywhere; idle CPU passes but for one GNOME Wayland run (0.60 %); start passes but for one KDE X11 run (865 ms).
- Memory is 1–9 MB over 130 MB in every session.
- The test PCs draw in software, so these are not the development PC's figures; a PC with a graphics chip reads differently.
- **Decided (owner, 2026-12-18, ADR-0096):** Linux has its own limits of 1000 ms and 150 MB, so every start and memory reading above passes. Commit and idle CPU stay ADR-0070's, so the one 0.60 % idle reading still fails.
- All four sessions drew the keyboard, its notice, Settings, a tip and Snip correctly on the shared device.
