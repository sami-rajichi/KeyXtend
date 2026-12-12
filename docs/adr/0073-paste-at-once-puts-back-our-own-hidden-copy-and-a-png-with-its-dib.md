# 73. Paste at once puts back our own hidden copy, and a PNG with its DIB

- **Date:** 2026-12-11
- **Status:** Accepted (2026-12-11), from the owner's decisions of that day. Extends ADR-0048 decisions 4 and 5 for two cases; ADR-0048 stands otherwise. ADR-0056 decision 2 stands: Snip's Copy is still a kept write.

## Context

- With Paste at once on, a dictation right after one of our own Copy buttons was typed letter by letter, until another app copied or cleared.
- Voice's bar Copy and its History Copy write through `ClipboardWriter::write`, which sets only the number markers. The watch told that copy as `Marked`, and ADR-0048 decision 5 holds a mark that is not our echo like a skipped app's copy, as number markers alone may mark a password.
- A picture copied as PNG and DIB, by Snip or any app, is kept as the PNG alone. ADR-0048 decision 4 answers no for a kept entry it cannot read whole, so every such picture made Paste at once type.
- The owner's rules: dictated text never fills either clipboard history, voice and Snip stay as they are, and the fix lives in the clipboard history's lend, the one place that borrows the clipboard and puts it back.

## Decision

1. **Our hidden writes carry a token.** Every `write` and `write_lent` also sets a KeyXtend-only format holding a token read from the system's random source once per run, first, before the markers and parts. Its name and length come from the platform's adapter table; a kept write carries none.
2. **The watch tells our own copy.** A copy that holds this run's token is `ClipNote::Ours`, still unread, markers or not, so a hidden write cut short after its token is ours too. A marked copy without it, or with another run's token, stays `Marked`.
3. **Our own copy comes back.** `Ours` that is not our write's echo holds the board as an unnamed copy: a lend reads its text through `Clipboard::unmarked_text`, within `back_chars`, and puts it back with `write`. It is never kept in either history. An `Ours` while an echo is due counts as that echo, as `Marked` did. A lent write that fails with `Io`, which comes only once the clipboard was emptied, takes its own note, `Ours` or a clear, as our echo, so the put-back still comes; a `Busy` or `Refused` write left the clipboard as it was, so nothing goes back and no note is awaited.
4. **A PNG alone comes back whole.** When the entry on the clipboard is a PNG alone, the lend asks the media worker for its DIB with Insert's `DibAsk`, with the paste, which never waits for it; a paste not written or started too late puts the picture back the same way. After `paste_gap_ms` it puts back PNG and DIB; a refusal, a DIB past `max_entry_mb`, or no DIB within `media_ms` of the ask puts back the PNG alone, as Insert does. A new Paste at once ask in time, or an Insert, while only the DIB is awaited puts the PNG back alone at once, then goes on as usual. A late or stray answer is dropped.
5. **The rest stands.** A foreign mark, a presence-marked copy, a skipped app's copy, a text that left the history or a take read, and a kept entry the store cannot read behave as ADR-0048 and its notes say.

## Other platforms

- Each platform's writer must set its own format and this run's token first on every hidden write, and its watch must tell a copy holding that token as `Ours`, a marked one without it as `Marked` (P15).
- Its writer fails with `Busy` or `Refused` only while the clipboard is as it was, and with `Io` only once it was emptied, as the port says.

## Consequences

- Paste at once pastes at once after voice's Copy and after a copied picture, and puts back what the clipboard held.
- A program that reads the clipboard while our copy is there can read the token and pass a copy as ours. It could already read that copy, and the presence markers are still checked live, so no private copy is read.
- A put-back picture waits for its DIB up to `media_ms`, so the lent text may stay on the clipboard that long. A new dictation in that time still pastes: the PNG goes back alone first, and the new lend asks its DIB again, so the picture can still come back whole.
