# 102. Linux and macOS reach HTTPS through rustls

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's Linux voice work. Fills the "own HTTPS stack" that ADR-0047 left to P15, for the `fetch` and `speech-net` jobs. Windows keeps WinHTTP, so ADR-0047's "no new HTTP crate" stands there.

## Context

- The worker's downloads and cloud calls reached the network through WinHTTP alone, so on Linux and macOS each one failed as a missing connection.
- Linux has no HTTPS service every desktop offers. Its libcurl is a library a PC may lack, and the worker is one program: without it, pictures and the backup box would not start either.
- `kx-platform-net` already holds the rules: checked addresses, listed hosts, redirects followed by hand, ranges, stall times and a stop. An adapter only has to send one request and read one answer.

## Decision

1. **One adapter for both.** `TlsHttp` in `kx-platform-net` serves Linux and macOS behind the same `Http` port. Only the worker builds it; tidy keeps `rustls` out of the app.
2. **TLS by rustls**, 1.2 and 1.3, on AWS-LC, its own default, which also guards recorded traffic against a later quantum computer. `ring` was refused, as rustls marks it as outdated for lacking that.
3. **The system's trust.** `rustls-platform-verifier` checks each certificate against the system's trusted list: the CA bundle on Linux, the Security framework on macOS. Nothing of a request is sent before that check passes.
4. **A small HTTP/1.1 of our own.** One request per connection: its head in one wiped block, as a header may hold a key, and an answer read by `httparse` under our caps. The handshake and the answer's head each end within one stall time, however slowly their bytes come; then each read waits its own. A client crate would keep copies of that head and has no wait per read, which the stall rule needs.
5. **No proxy.** The worker goes straight to the server; a PC that only reaches the web through a proxy cannot download or use cloud voice there. Windows follows the system's proxy settings.

## Consequences

- The Download button and cloud voice work on Linux, and the same code serves macOS once its voice is checked by hand.
- A TLS fault is ours to ship: `cargo audit` watches these crates in CI, and the update rule ships security fixes first.
- The Linux worker grows by about 1 MB of the download.
- The HTTP part is plain Rust over any stream, so its tests run on every system; the TLS tests run on Linux and macOS against a server on the same computer.

## Alternatives

- **The system's libcurl:** kept up to date by Linux itself, but a PC without it would lose the whole worker, and each system ships another TLS under it; refused.
- **A client crate (`ureq`, `reqwest`):** more crates, copies of the key we cannot wipe, and no wait per read; refused.
- **WinHTTP's place taken on Windows too:** one client for all, but Windows' own follows the user's proxy and gets its fixes from Windows Update; refused.
