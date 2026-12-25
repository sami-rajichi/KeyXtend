# kx-mod-news

The new-version look (P14, [ADR-0111](../../docs/adr/0111-the-new-version-look.md)): it asks once a start whether KeyXtend may look for new versions, reads one small file a week after a yes, and tells the person when a newer version exists. It downloads and installs nothing.

## Services

| Service | Direction | Use |
|---|---|---|
| `News` (`NewsKey`) | needs | Reads which version the project's page names, in a worker job of its own. |
| `WebLink` (`WebLinkKey`) | needs | Opens the download page in the browser at a click on the banner's button. |
| `Calendar` (`CalendarKey`) | needs | The date of the last look. |

It provides no service. It hears `LookNow` from Settings and the answers to its own notices, raises the `notice.news-*` notices, and tells with `Looking` whether a look the user asked for runs.

## Capabilities

| Capability | Why |
|---|---|
| `Network` | It gates the look. The voice module holds it too, for its downloads and cloud services. |
| `OpenLink` | It gates the browser link. |

The events need no capability.

## The table

`news.toml`, compiled in, holds what no setting may change: the file's address, the download page and the most bytes the file may hold. A test keeps both addresses on one host. The file is a JSON object such as `{"version": "1.2.3"}`.

## Settings

The `[news]` section:

| Key | Default | Range | Use |
|---|---|---|---|
| `look` | `ask` | `ask`, `on`, `off` | `ask` asks at each start until Yes or No. |
| `every_days` | 7 | 1 to 90 | Days between two looks. |
| `retry_h` | 24 | 1 to 168 | Hours of rest after any look before the next planned one, so also before a failed one is tried again. Linux and macOS count only the time awake. |
| `check_s` | 3600 | 60 to 14400 | Seconds of the longest single wait, after which both clocks are read again. |
| `wait_s` | 15 | 5 to 300 | Seconds without a byte before a look stops. |
| `job_mb` | 256 | 32 to 1024 | The most memory a look's job may take. |
| `looked_at` | 0 | from 0 | When the last look read the page, in seconds since 1970; the module writes it. |

Settings shows a switch for `look` and the button Look now, both on the About page that Features and system opens.

## Parts

- `plan`: what the date leaves of the wait for the next look. `actor/when` adds monotonic time, the longest single wait and the rest after a try.
- `actor`: the question, the looks and their answers, on the `kx-news` thread; each look and each open of the page runs on a short thread of its own, so a stop never waits on the network.
- `module`: the start and stop, and what this run already asked, told and tried, with a press not answered yet; it outlives the module's restarts.

## Public API

`NewsModule::new(version)`, `ID`, `MANIFEST`, `SPEC`, `NewsSettings`, `Look`, `Table` and the settings' key names and ranges.

## Security

See `docs/security/kx-mod-news.md`.
