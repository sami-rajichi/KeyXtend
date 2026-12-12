# kx-mod-clipboard

Clipboard history (spec §7, ADR-0034): the module that keeps what the user copies, sealed on disk, and the panel that pastes it back through the keyboard (ADR-0033). The parts below it are pure and tested alone.

- **Entries** (`entry`, `hash`, `order`, `find`): an entry per copy, its kind, title and search text; the history in pinned-then-newest order; folded search.
- **Limits** (`keep`, `follow`): days, entry and byte caps, the free-space floor, and follow-the-clear, which drops what an app clears unless pinned.
- **Store** (`store`): day folders and a pinned folder on the `SealedShelf`, each with a versioned list; blobs, thumbnails, moves and a damaged list set aside.
- **Panel** (`panel`, `view`): keys and clicks to `Do`, ticks in order, paged rows, the preview and the Delete-all question; `view` builds the `ClipPage` the ui draws.
- **Insert** (`insert`): the ticked entries in tick order, a join between texts pasted as text (never Enter), files still there or never probed, and those out of reach skipped.
- **Media** (`media`): thumbnails, previews and an inserted PNG's DIB made by the `Pictures` worker on `kx-clip-media`; file checks on `kx-clip-files`, as a drive out of reach can block; only a drive path is probed, never through a link, so a share or a link shows no size.

## The module

`ClipboardModule` loads the history, watches the clipboard and runs the `kx-clip` actor. A locked shelf, or a list from a newer version, fails the start with nothing changed; the kernel tells it and offers Try again. The actor:

- takes copies from a queue of `queue_copies`, dropping the newest in a flood, keeps each within the limits (asking the shelf only its drive's free bytes, never a walk of its files), moves a twin up, and shows a note for one too big, out of disk room, or past a full pinned list;
- toggles the panel on `ClipOpen`, waits for the ui's `ClipAct::Rows`, then draws one `ClipView` per change;
- inserts with one `PasteAsk` per step, waits for `Pasted`, then `paste_gap_ms`, and writes a join only once the entry after it is read; a PNG goes with the DIB the worker makes within `media_ms`, or alone when none comes; a failed write, a paste that never comes, a file check past `check_ms` or nothing left to paste stops with a note, and the panel closes when all went in;
- answers a module's `ClipTake` (Quick-fill's, or the voice key page's Paste) with the clipboard's text, read within the take's cap, and only to that module; it forgets the newest entry only when it is an unpinned text of this copy, with an unpinned entry of that text alone copied within `take_wait_ms` of it, and no copy of that text the watch reads within `take_wait_ms` after the take is kept; a text too long, a busy clipboard or no text forgets nothing;
- pastes another module's `PasteText` once through the keyboard, its text written with the presence markers so other clipboard tools leave it alone, and puts the clipboard back after `paste_gap_ms`, unless a copy came meanwhile, or leaves it empty when that copy left the history or a take read it; our own hidden copy, such as voice's Copy, goes back hidden and is never kept, and a PNG alone goes back with the DIB the worker makes, or alone after `media_ms` (ADR-0073); it answers no, writing nothing, when a presence marker is on the clipboard (checked live as it reads, `Clipboard::unmarked_text`), after a skipped app's copy or a foreign mark that is not our echo, when the read fails, or when the store cannot read the kept entry there (ADR-0048);
- saves `save_ms` after a change, sweeps at local midnight, and on stop closes the panel and frees the chord (`HistoryWanted { on: false }`).

## Services and capabilities

| Service | Use |
|---|---|
| `Clipboard` | Watches copies, checks the files of file entries, reads the text for any module's take, and reads the unmarked text a lent paste puts back. |
| `ClipboardWriter` | Sets the clipboard for each insert step, writes a lent paste's text (`write_lent`), and puts the clipboard back. |
| `SealedShelf` | Keeps the history sealed, and tells the drive's free space. |
| `Pictures` | Draws thumbnails and previews in the worker, and makes the DIB an inserted or put-back PNG goes with. |
| `Calendar` | The local day, for day folders and the midnight sweep. |

| Capability | Why |
|---|---|
| `ReadClipboard` | It gates `Clipboard` and the panel events (`ClipPanel`, `ClipKey`, `ClipView`, `ClipAct`, `ClipTake`, `ClipTaken`; ADR-0035). |
| `WriteClipboard` | It gates `ClipboardWriter`, `PasteAsk`, `Pasted`, `PasteText` and `TextPasted`. |
| `SecretStore` | It gates the `SealedShelf`. |

It provides no service.

## Settings (`[clipboard]`, version 1)

The defaults live only in `defaults.toml`, each with its one-line meaning; the ranges are named constants in `src/settings.rs`.

| Group | Keys |
|---|---|
| Limits | `keep_days`, `media_days`, `max_entries`, `max_mb`, `min_free_mb`, `max_entry_mb` |
| Follow and skip | `clear_follow_s`, `skip_apps` |
| Insert | `join_breaks`, `join_rule`, `paste_gap_ms`, `paste_wait_ms`, `back_chars`, `check_ms`, `history_key` |
| Text | `search_chars`, `title_chars`, `preview_chars` |
| Pictures | `thumb_px`, `preview_px`, `max_pixels`, `media_ms`, `worker_idle_s`, `worker_mb`, `restart_ms`, `restart_max_ms` |
| Platform | `open_ms`, `poll_ms`, `queue_copies`, `take_wait_ms`, `save_ms` |

## Public API

`ClipboardModule`, `ID`, `MANIFEST`, `ClipSettings` (with `from_defaults` and each part's config) and its `SPEC`; the parts above are public for tests and tools.

## Tests

`cargo test -p kx-mod-clipboard`: unit tests drive the actor without a thread on the fakes, and `tests/clip` runs the module on the fake host.

## Security

See `docs/security/kx-mod-clipboard.md`.
