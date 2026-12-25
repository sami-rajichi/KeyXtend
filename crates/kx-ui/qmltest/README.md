# Qt Quick tests

This is the one place that says how to run them. `cargo test -p kx-ui --test texts` writes the fixtures and the icon
plugin first.

On a PC someone uses, run each test offscreen, never on the real screen, at display scale 1 and again at 1.5: tests
that hover move the real pointer (`pointer.js`). CI runs them at scale 1 only, on Windows' own display and on Linux
and macOS offscreen, so a local run covers both scales.

Set these in the same shell as `qmltestrunner`, from the repository root:

| Variable | Value | Why |
|---|---|---|
| `QT_QPA_PLATFORM` | `offscreen:configfile=crates/kx-ui/qmltest/offscreen.json` | One 1920 × 1080 screen. Qt splits this value on colons, so give a path with no drive letter; a relative one works. |
| `QT_QPA_FONTDIR` | `C:\Windows\Fonts` | Windows only: its offscreen platform finds the system fonts here. Linux finds them through fontconfig and macOS through Core Text. |
| `QML_DISABLE_DISK_CACHE` | `1` | Every run reads the QML as it is now. |
| `QV4_GC_TIMELIMIT` | `0` | Each garbage collection runs whole, as the app pins it; Qt 6.11.2's step-by-step ones can free a new window's children (ADR-0071). |
| `QSG_RENDER_LOOP` | `basic` | The app's render loop (ADR-0021). In the threaded one a QML Timer runs on the vsync animation clock, which can run ahead of the wall clock, so a tip's wait ends early. |
| `QT_SCALE_FACTOR` | `1`, then `1.5` | Both display scales the tests must pass at. |

Then run one test with Qt's `bin` folder on `PATH`, for example
`qmltestrunner -input crates/kx-ui/qmltest/tst_snip_editor.qml -o target/qmltest.txt,txt`. Qt writes its log only to
that file, never to a redirected output, and the exit code counts the failed tests.

A place or size read after a change waits for polish (`waitForPolish`). A test waits for a frame only when it reads
pixels or state a frame sets, such as a snip shadow's `drawn`, and says so. A window shown for the first time sizes its
content only when Qt hears its first resize, with nothing to polish meanwhile, so a test points at it after
`Pointer.sized`.

Offscreen differs from a real display in a few ways the tests allow for:

- Every shown window takes the keys, even one that refuses focus, so a key test gives its own window the keys back.
- `grabImage` cuts in Qt units from a picture in device pixels, so pictures at 1.5 go through `Board.grab`.
- Offscreen, FreeType draws the fonts on Windows as on Linux, while macOS keeps Core Text, so where FreeType draws
  `tst_fit` checks a label's advance at its size, not the drawn size (`fonts.js`).

`tst_shown.qml` measures what `kx-gates shots` takes pictures of, such as the words over the keys, and holds
`fixtures/shown.js` to it. After a change of the table's words, a text or a layout it fails and prints each line that is
not so any more after `SHOWN`: run it offscreen on Windows at scale 1.25 with `-o target/shown.xml,xml`, as only that log
is UTF-8, and put these lines into the fixture by hand. Elsewhere it holds only the names, as the letters are not as wide,
and a page of Settings that its words fill is drawn with the rows that the fixture has.

Four more do the same, each with a fixture of its own; what they show the `texts` test writes from the tool's own made-up
lists. Run all five before a take, as a run waits for what they hold:

| Test | What it measures | Fixture |
|---|---|---|
| `tst_shown.qml` | the keyboard, its words and Settings | `shown.js` |
| `tst_shown_beside.qml` | the banner with the app's own notices, the tray icon's menu, the bubble and a grey key's label | `shownbeside.js` |
| `tst_shown_panels.qml` | the panels, the strip of small keys and the banner | `shownpanels.js` |
| `tst_shown_voice.qml` | the dictation bar and the Voice panel | `shownvoice.js` |
| `tst_shown_snip.qml` | Snip's windows | `shownsnip.js` |
