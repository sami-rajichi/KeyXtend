# 95. Linux shares one OpenGL device among our windows

- **Date:** 2026-12-18
- **Status:** Accepted (2026-12-18), from P15's Linux budgets. Carries ADR-0021's one device to Linux; Windows is unchanged and macOS shares none yet.

## Context

- ADR-0021 has every Qt Quick window adopt one shared device. Its glue made only a Direct3D 11 device, so on Linux each window made its own OpenGL context, with its own caches.
- `g8 linux` in the KDE test PC read 192 MB of made-in-memory pages at idle, against ADR-0070's 130 MB. The allocator's settings moved it by 1–4 MB only.
- Qt Quick takes one shared `QRhi` on OpenGL as on Direct3D, given a fallback surface to draw on between windows; the app already draws every window on the GUI thread (`QSG_RENDER_LOOP=basic`).

## Decision

1. **One OpenGL context on Linux.** `device_new` makes an OpenGL `QRhi` on the GUI thread, with an offscreen fallback surface the device owns and deletes after it. Every window adopts it, as on Windows.
2. **See-through by default.** The context asks for the alpha bits Qt Quick gives a see-through window, as most of ours are; Settings' solid window draws on it too.
3. **Losses and rebuilds stay ADR-0021's.** A lost device, a failed window or a frame off the GUI thread follow the same rules; Linux pins no adapter, so a rebuild's pick changes nothing there.
4. **Tested on Qt's X11 platform.** The device test runs on Linux when Qt draws on X11, as the app does; CI runs it under Xvfb with Mesa's software OpenGL.

## Consequences

- Idle memory in the KDE test PC fell from about 192 MB to 131–141 MB, with the start time and idle CPU unchanged ([test report](../test-reports/2026-12-18-p15-linux-budgets.md)). The keyboard, its notice, Settings and Snip draw as before in all four sessions.
- The test PCs draw in software (llvmpipe), so their readings are not the development PC's; a PC with a graphics chip will read differently.
- CI's Linux job installs Qt's X11 platform libraries and Mesa for the device test.

## Alternatives

- **Keep one context per window:** about 50 MB more at idle; refused.
- **Draw in software for everyone:** the processor would draw every frame; refused, as in ADR-0021.
