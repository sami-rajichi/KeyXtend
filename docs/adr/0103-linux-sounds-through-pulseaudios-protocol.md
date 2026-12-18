# 103. Linux plays its sounds through PulseAudio's protocol

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's Linux checks. Brings the app's sounds to Linux, and ADR-0101's microphone a check that one exists.

## Context

- On Linux the app made no sound: key clicks, the mouse module's sounds and voice typing's tones all went to a speaker that does nothing.
- Every desktop Ubuntu runs a sound service that speaks PulseAudio's protocol: PipeWire since 22.10, PulseAudio before. Both answer on a socket in the user's own runtime folder.
- With no microphone, PipeWire and PulseAudio name the speakers' own echo (a "monitor") the default source. ALSA then opens it, so voice typing listened to the speakers and said "Listening…".

## Decision

1. **The protocol, in Rust.** The `pulseaudio` crate speaks it over the user's own socket, so nothing of C is loaded into the app and no package of the system's is needed.
2. **One shared speaker thread.** The thread, its queue, the voice pool and the idle stop leave the Windows adapter for `kx_platform::speaker`. Each system fills one trait: `XAudio2` on Windows, the sound service on Linux.
3. **We mix.** One stream for the app: our mix adds the clips that sound at once and says when nothing does, so a click starts with no silence queued before it. The stream pauses once idle, as `XAudio2`'s engine stops.
4. **Every wait ends.** A service that does not answer within the table's time loses its sounds, never the keyboard. The first failure is logged once.
5. **A PC with only echoes has no microphone.** Before each dictation the app asks the service for its sources. When every one is a monitor, the answer is `NoMic` and no worker starts; with any real one, or with no such service, the worker opens ALSA's default as before.

## Consequences

- Sounds follow the system's own volume, under "System Sounds", and its default speaker.
- A user who picks a monitor as the default source on purpose can still dictate from it while a real microphone is there.
- The library is pure Rust and speaks to the socket alone; it is never asked for a network address.
- macOS stays silent until its own adapter is built.

## Alternatives

- **`cpal` in the app:** it needs ALSA's library in the app's process and opens a device per stream; the app links no sound library (ADR-0004). Refused.
- **`libpulse` or `libcanberra`:** C libraries a PC may lack, one of them made for files on disk; refused.
- **`cpal`'s own side of the protocol, in the worker, for the microphone check:** one more crate and a second copy of the protocol in the package; refused.
- **PipeWire's own library:** C again, and no PulseAudio on older systems; refused.
