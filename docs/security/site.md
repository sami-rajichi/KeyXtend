# Security note: the website's page

- **Owner:** product owner
- **Last review:** 2026-12-25 (P14, the downloads: the cards lead only to files a release makes, the Copy key writes one command and reads nothing, and the reader's system is asked for on the spot)
- **Status:** Reviewed
- **Scope:** `cargo xtask site` and its commands `test`, `stills`, `speed` and `stand-ins`, the sources in `site/`, and the one HTML file made from them (ADR-0117). Publishing it is another task.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| Read `site/`, the pictures the table names, the app's `defaults.toml`, `settings-page.toml` and texts | The page is made from them. | No page. |
| Write one file in `target/site` | The made page. | No page. |
| Write in `site/pictures/shots` and `site/shots.toml` (`stand-ins` only) | Drawings that stand in for pictures of the app until these are taken. One of the real app is never written over. | A new chapter cannot be laid out before its pictures are taken. |
| Write in `target/book` (`test`, `stills`, `speed` and `stand-ins`) | The test page, the pictures, and the browsers' profiles while they run. | No proof that the book works. |
| The page runs its own script in the reader's browser | The desk and the book, and the reading page's outline and field. | The plain text still shows, with plain links to the chapters. |
| The Copy key writes one command to the reader's clipboard | One finger cannot mark words in the book. | The reader marks the command on the reading page. |
| The page reads which system the browser names, and whether its screen can be touched (`navigator.userAgent`, `navigator.maxTouchPoints`) | The reader's own download stands out. | Both keys and cards look alike. |
| The page keeps one short address, such as `#en-mouse`, in the reader's browser | The ribbon: the book opens where it was left. | The book opens at its beginning; it works all the same where storage is refused. |
| Start Edge or Chrome of this computer (`cargo xtask site test`, `stills`, `speed` and `stand-ins` only) | The page is tested, pictured and timed in a real browser. | No proof that the book works. |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The page and its sources | Public | The repository, and the made file | No | As long as published |
| The words typed into the reading page's field | Sensitive | The open page's memory | No | Until the field is emptied or the reader leaves the page |
| The pages a reader came from by a name | Sensitive | The open page's memory | No | Until the reader leaves the page |
| The system the browser names | Public | Nowhere; it is asked for each time the page needs it | No | None |
| The last page read, as that address | Sensitive | The reader's own browser (`localStorage`, one entry) | No | Until the reader clears it |

The page sets no cookie and sends nothing. A click on a download is an ordinary link to the project's release on GitHub, which sees what it sees of any visitor.

**The Copy key** writes only on a click, and only the command that stands in the page. It never reads the clipboard, and the page asks for no permission. Where the browser gives no clipboard, it copies through a field that is there for that moment alone; where that is refused too, the card says so and leads to the text.

The entry in `localStorage` is read back through a strict pattern that knows only the book's languages and pages.

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| `[workspace.metadata.site]` | Typed; unknown keys, paths out of the project, empty lists and links without `https` refused; `cargo xtask tidy` checks it in CI | N/A | No |
| Templates, styles, scripts | Strict readers that refuse what they do not know, by file and line; links to other folders refused | The page's `limit_mb` | Property test: no text makes the template reader panic |
| Texts, the site's and the app's | An escape cut short (`\u41`) is refused first, as `fluent-syntax` 0.12 panics on one before an accented letter. Then `fluent-syntax`, and a step that refuses what it cannot fill in as the app does | The page's `limit_mb` | Property tests: random files read as in `fluent-bundle`, and none makes the parser panic |
| The tables `shots.toml` and `ways.toml` | Typed; unknown keys refused; each picture's size is read from the PNG itself, and each mark must lie inside it | The page's `limit_mb` | No |
| The browser's answers (`test`, `stills`, `speed`, `stand-ins`) | Its port is read from its own profile; a small WebSocket client over this computer only; answers read as JSON | `wait_s` for each answer; no size limit, as the browser is the one this command started | No |
| Pictures and fonts | PNG, SVG, TTF and WOFF2 by extension and by their first bytes; written as data, never drawn or run here | The page's `limit_mb` | No |
| The app's sounds | Named by their event in the app's own table; a file must have the app's format to the byte, by `kx-theme`'s strict reader; written as samples that the page's script plays | `max_ms` for each file, and the page's `limit_mb` | No |

## What stops a build
- **Texts:** missing in a language, used nowhere, blank, written twice, left in English, or with a fact or a mark another language lacks. Words typed in a template or its data, and any markup in a text but its three marks.
- **Loading from elsewhere:**
  - in a template, any element or attribute off the list (forms, frames, handlers, `style=`, `srcset` and the like), and an image that is not the site's own picture;
  - in a style, `@import`, a `url()` or `image-set()` that is not the site's own picture, a `\` outside quotes, and a quote its line leaves open;
  - in a script, an address with a scheme's or a host's two slashes in quotes, also written `\/\/` or `https:/`, and the names in the table's `banned`. A scheme may stand alone in quotes, as in a comparison, if no `+` joins it.
- **Links:** an address off the table's `links`, one that climbs out of it (`..`, a tab or a line end inside), one with a `%`, behind which any letter can hide, or a place in the page that does not exist.
  - Under the project's releases only the files of this version's release are allowed, to the letter; the release workflow and the page take them from one list.
- **Parts behind a switch** (`[workspace.metadata.site.parts]`): one without its switch, without its end, inside another, or that gives an id. A part that is off is read and checked like any other, and then left out of the page whole; what it gives may stand nowhere else in the page.
- **Personal data:** an e-mail address, a person's folder, or a web address that is neither on the list nor `example.com`.
  - Every source is read, SVGs too, for a fault with its line. Every finished text is read again, so one put together from parts is found.
  - In a text any `name.ending` is a web address, unless the table's `files` lists the ending. The message never repeats what it found.
  - Each is read as it stands and without its invisible characters, and an address inside another counts. A translator's note may name a text as `welcome.hold`.
- **Pictures:** a PNG with a part no one sees or with bytes after its end, a file that is not what its name says, and an SVG with a script, a handler, an address or typed words. An SVG's notes stay out of the page.
- **Pictures of the app:** one without its line in `shots.toml` or the other way round, a size that is not its own, a shot that lacks a language or a lamp, or stands both for one language and for all, a mark that is missing or lies outside. The page to be published takes no stand-in; `--check` and the test page do.
- **Names of the app:** a key, a page or a row of the app that a text, a heading or a picture's words name and `ways.toml` leads nowhere, or to a page that does not exist.
- **The page:** a place left unfilled, two elements with one id, an id with a mark other than `-` and `_`, or a size over the limit.

## The browser the tests use
- **Not the reader's own:** it starts without a window, with a new profile inside `target/book`, and never reads the profile of the person at the computer. The profile and the browser's own temp folder are deleted when the command ends. A command that is ended from outside leaves its browser and profile; the next one ends that browser, once it has said itself that it was started with that profile, and deletes it. A folder that cannot be deleted is told.
- **Open to this computer only:** its control port listens on 127.0.0.1 and closes with it. While it is open, another program of the same person could steer that empty browser; it holds nothing.
- **The test page is not published:** `test.html`, in `target/book` and not beside the page in `target/site`, is the page with a second script from `site/tests/`, which has a hash of its own in that page's policy. `index.html` never holds it.

## Threats (STRIDE-lite)
- **Spoofing:** links lead only to the project's own pages.
- **Tampering:** the page's policy names its one style and one script by SHA-256, so an added one does not run. Every line end becomes the one the browser reads, or the hash would not fit. Someone who can change the whole file can change the policy too; the publishing task guards that.
- **Information disclosure:** the checks above, and a policy that starts from `default-src 'none'` and lets in pictures, fonts and sounds only as data inside the page.
- **Denial of service:** none; a build that fails leaves the last good page.
- **Elevation:** every value is escaped by where it stands: text, attribute or the script's data. The licences at the end are the repository's own files, escaped as text. A picture that the script takes from its `<noscript>` becomes an image's source and nothing else, which the policy holds to data.

## Findings
### Must fix (blocks Definition of Done)
- None.
### Should fix (tracked issue)
- None.
### What a review must look for in a script
The policy stops a script from loading or sending through the page. It does **not** stop it from leaving for another page, and it knows nothing of `RTCPeerConnection`. The build finds banned names only as plain words. So a person looks for:
- **leaving:** `location`, `open`, `navigation`, or a click made on a link. The book's one use, in `site/scripts/73-address.js`, sets only what follows `#`;
- **names and addresses built from parts:** `window["RTC" + …]`, `["https:", …].join(…)`, or any `[…]` on `window`, `document` or `navigator` whose name is not plain;
- **escapes in a name or an address:** `\x2f`, `\u002f` and the like;
- **words people read,** which belong in the texts.
### Accepted (with reason)
- **A picture's pixels, words in a script and `content` in a style are not read.** No tool here can judge them; a review does, and `kx-gates shots` draws only made-up data.
- **A bare host counts only in texts.** Elsewhere it looks like a file or a property.
- **A bare `@name` without its site passes,** as does a number typed by hand. Neither can be told from other words; a review does.
- **Two texts side by side in a template are read apart,** so an address split between them passes. No one does that by accident.
- **Others can show the page inside a frame.** A policy inside a page cannot forbid that, and GitHub Pages sets no headers. The page has no sign-in and nothing to click by mistake.
