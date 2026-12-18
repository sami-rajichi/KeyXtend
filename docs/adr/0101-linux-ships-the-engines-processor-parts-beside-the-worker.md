# 101. Linux ships the engine's processor parts beside the worker

- **Date:** 2026-12-18
- **Status:** Accepted (2026-12-18), from P15's Linux voice work; the owner's hands-on on Linux confirms it. Adds Linux to ADR-0044's loadable parts. Windows keeps its card part and its list.

## Context

- ADR-0044 loads the engine's parts from the worker's own folder. On Windows that is the stage's root, beside the app.
- Linux's stage mirrors Qt's layout (`bin`, `lib`, `plugins`), and the stage refused the engine with a layout.
- On Linux the engine's build leaves its libraries in its own build folder, and the worker has no search folder, so it does not start. The engine's crate hands those folders to the program's build for packaging (`DEP_TRANSCRIBE_CPP_RUNTIME_DIR`, `_MODULE_DIR`).
- Neither test PC has a graphics card Vulkan can use, so a Linux card part cannot be checked by hand.

## Decision

1. **One list per system.** Each system's stage table names its own engine parts and build features. Windows keeps ADR-0044's list, its card part and its graphics driver rule.
2. **Beside the worker.** On Linux the parts sit in `bin` with the worker, which finds them through its RUNPATH `$ORIGIN`. The processor variants load from there, as ADR-0044 decision 2 says.
3. **The build copies them.** On Linux the worker's build copies the engine's libraries and processor variants beside the worker, by the names the loader asks for, from the folders the engine's crate hands on.
4. **Processor only.** Linux ships the same nine processor variants as Windows, so any processor of the last 15 years gets a part that suits it. The card part waits for a PC it can be checked on.
5. **The microphone.** Linux hears the default microphone through ALSA (`cpal`), which reaches PipeWire or PulseAudio through their ALSA plugin. macOS waits for a hands-on check.

## Consequences

- `cargo run` and the stage both start the Linux worker with its engine; a missing processor part is refused, as on Windows.
- Linux needs the system's `libasound.so.2`, which every desktop Ubuntu has; a .deb depends on `libasound2t64`.
- Linux dictation runs on the processor only, so it is slower than on a Windows PC with a checked card.

## Alternatives

- **Read cargo's build messages for the engine's folder:** more stage code, and `cargo run` would still fail; refused.
- **Link the engine statically:** loses ADR-0044's processor variants, so an old processor might not run it; refused.
