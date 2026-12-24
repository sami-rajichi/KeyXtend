# kx-mod-selection

The selection chips (P10, ADR-0041): selected text in another app shows Copy, Cut, Paste and Translate keycaps by its last line, and a click into an editable box shows Paste by the caret, or by the keyboard when the app hides where it is (ADR-0106). Only Translate reads the text, once at a click after one consent, to open the chosen site's page in the user's browser; the keyboard sends every edit's keys.

The crate holds the module's pure rules: which keycaps show (`chips`), the strip's show and hide state machine on `Mono` time (`Strip`), the Translate link (`Site::link`, `Site::target`), the compiled-in site table (`sites.toml`) and language table (`langs.toml`). `SelectionModule::default()` runs them on the `kx-selection` thread: it looks when the watch tells a change or a click ends outside, asks the keyboard for each edit, and opens Translate's page on a short `kx-selection-open` thread.

## Services

| Service | Direction | Use |
|---|---|---|
| `SelectionWatch` (`SelectionWatchKey`) | needs | Tells focus and selection changes, looks at the focused box with no text, and reads the selection once for Translate. |
| `WebLink` (`WebLinkKey`) | needs | Hands the Translate link to the desktop shell, which opens the user's browser. |

It provides no service.

## Capabilities

| Capability | Why |
|---|---|
| `ReadFocusedText` | It gates the selection watch, Translate's one read, and the keyboard's `Typed`, `TypingModeAsk` and `AimedLine`. |
| `Selection` | It gates the chips' events: `ChipsView`, `ChipAct`, `EditAsk` and `EditDone`. |
| `OpenLink` | It gates the browser link; the voice module (ADR-0047) and the new-version look (ADR-0111) hold it too. |

It holds no `InjectInput`; it hears the ungated `PointerPressed`, `PointerReleased`, `AssistChanged`, `BoardPlace`, `PressesAsk` and `NoticeAnswered`, and wants presses (`PressesWanted`) while it runs. At start it asks for the keyboard's place (`BoardPlaceAsk`), Grab's state (`AssistAsk`) and the aimed line (`TypingModeAsk`), so any start order works.

The strip machine owns every show rule, the minimised and tray ones too (from `BoardPlace`), and each `ChipsView` carries the keycaps' `Legend` from `look`, so the ui reads none of these settings.

## Settings (`[selection]`)

| Key | Default | Range | Meaning |
|---|---|---|---|
| `on` | true | | The whole helper. |
| `copy`, `cut`, `paste`, `translate` | true | | Each keycap. |
| `caret_paste` | true | | Paste by a caret just clicked into. |
| `caret_s` | 5 | 2–30 | Seconds the caret's Paste stays. |
| `look` | "both" | "both", "icons" or "words" | What each keycap shows (`Legend`): its icon and word, or one of them. |
| `minimised` | true | | The chips show while the keyboard is minimised. |
| `translate_to` | "" | a short tag of letters and hyphens | Translate's language; empty, or one `langs.toml` no longer lists, asks on the first Translate, with the user's languages as answers. |
| `translate_site` | "google" | an id in `sites.toml` | The translate site. |
| `translate_chars` | 1000 | 50–5000, within the site's limit | The most characters Translate sends. |
| `translate_ok` | false | | The user said yes to sending selected text to the site. |
| `click_ms` | 600 | 100–2000 | How long after a click the caret's first move is still that click's, as an app may take the click late; a later move is the user's. |
| `settle_ms` | 120 | 30–1000 | The wait after a change before a look. |
| `read_ms` | 250 | 50–2000 | The longest one look or read may take. |
| `looks_per_s` | 10 | 1–30 | The most looks in one second. |
| `consent_s` | 30 | 5–120 | Seconds a Translate question waits for its answer. |
| `edit_ms` | 5000 | 1000–30000 | The longest an edit or a Translate open may go unanswered; then its strip hides and the user is told. |

A bad value goes back to its default with the settings notice.

## Sites (`sites.toml`)

Each row has an id, a name, a link pattern with `{to}` and `{text}` once each, a character limit, the tags it takes whole, a fallback target, `link_max`, the most bytes of the whole encoded link, and `alias`, the tags it knows by another code (such as `nb` for `no`), tried for the whole tag, then its language and script, then its language. The table is checked at its first use; a bad table turns Translate off and never panics.

## Languages (`langs.toml`)

Each row has a code, which `translate_to` holds and the site's rules resolve, and the language's own name. The Settings page lists them after the user's own, and Translate's first question offers the first few as its answers; a pick saves `translate_to` and `translate_ok` together. A bad table offers no language and never panics.
