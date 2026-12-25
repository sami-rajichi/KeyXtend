# Assets

Fonts, icons, sounds and word packs that ship with the app. Every set keeps its licence file beside it. kx-ui's build compiles the first three into the app (ADR-0016): every font here and the icons the theme tokens (`icons.toml`) name as Qt resources, and the samples of the sounds `sounds.toml` names. `cargo xtask stage` copies the word packs beside the program (ADR-0032). A fresh clone builds without any download, and only a debug build reads this folder, for its word packs.

## Fonts

All fonts are SIL OFL-1.1 and ship unmodified.

- `fonts/ibmplexsans/`: IBM Plex Sans 3.201 (variable), from Google Fonts (upstream: https://github.com/IBM/plex). Reserved Font Name "Plex"; licence in `OFL.txt`.
- `fonts/ibmplexsansarabic/`: IBM Plex Sans Arabic 1.101 (Regular, Medium, SemiBold), from Google Fonts (upstream: https://github.com/IBM/plex). Reserved Font Name "Plex"; licence in `OFL.txt`.
- `fonts/notosansarabic/`: Noto Sans Arabic 2.012 (variable), from Google Fonts (upstream: https://github.com/notofonts/arabic). Licence in `OFL.txt`.
- `fonts/rubik/`: Rubik 2.300 (variable), from Google Fonts (upstream: https://github.com/googlefonts/rubik). Licence in `OFL.txt`.

## Icons

- `icons/lucide/`: 119 icons from Lucide 1.48.0 (`lucide-static`), https://lucide.dev, unmodified: the keys, the shortcuts layer, the panels, the top bar, Snip and Settings. ISC, and MIT for the ones derived from Feather; both texts are in `LICENSE`.
- `icons/win-logo.svg`: KeyXtend's own drawing of the Windows key legend, all rights reserved like the code. Windows and its logo are Microsoft trademarks; used only to label the Windows key.
- `icons/penguin.svg`: KeyXtend's own penguin for the Linux system key (ADR-0078), all rights reserved like the code. It is not Larry Ewing's Tux image.
- `icons/app/`: KeyXtend's own icon, all rights reserved like the code, and the one source of its picture and colours: `app.svg` (both keycaps), `small.svg` (the X keycap, for few pixels), and `settings.svg` and `settings-small.svg` with Settings' gear. After a change, `cargo xtask icons` makes every system's files in `packaging/` again.

## Sounds

All sounds are CC0-1.0 (text in `sounds/CC0-1.0.txt`), converted with `cargo xtask sounds`; `sounds/README.md` gives each file's source and command. kx-ui's build reads each file kx-theme's `tokens/sounds.toml` names with a strict reader (PCM in its `[format]`, whole frames, at most `max_ms`) and fails, naming the file, on anything else.

- `sounds/cherry-key-1.wav` … `-6.wav`: the key sound, a Cherry KC 1000 key in six takes, from "Keyboard Soundpack #1" by unicaegames (https://opengameart.org/content/keyboard-soundpack-1-typing-and-single-keystrokes).
- `sounds/mouse-click.wav`, `sounds/mouse-press.wav`: the right-click and pick-up sounds, from "Middle Mouse Click" by 1j01 (https://opengameart.org/node/186493).
- `sounds/card-down.wav`: the drop sound, from "Playing Card Sounds" by BMacZero (https://opengameart.org/node/118338).
- `sounds/recipes.toml`: KeyXtend's own candidate recipes, all rights reserved like the code; the shipping format is in kx-theme's `tokens/sounds.toml`.

## Voice

- `voice/silero-vad-v6.2-F32.gguf`: the voice detector, Silero VAD 6.2 converted to GGUF by handy-computer, unmodified; MIT, with its `LICENSE` and `NOTICE` beside it. `cargo xtask stage` puts it beside the worker (P11); `voice/README.md` gives its source and fingerprint.
- `voice/check-{en,fr,ar}.wav`: the graphics card's self-test clips, one FLEURS sentence each, unmodified; CC-BY-4.0, with `LICENSE-CLIPS.txt` beside them. They are staged beside the worker too.

## Word packs

- `words/`: the word packs (`<iso>.kxw`) that `cargo xtask words build` writes, shared under CC BY-SA 4.0 as `words/LICENSE.txt` says, with every source credited in `words/CREDITS.txt`; they ship as separate files beside the program. `words/packs.txt` lists the languages the build shipped (`cargo xtask words index` rewrites it).
- `cargo xtask words meter` counts the presses the chips save on the held-back sentences (spec §6 "Target"). Its times count only from a release build: a debug `--speed` run refuses to judge its ceiling and names the release command to run.

Add a font, icon or sound only after the `kx-licence-check` skill passes, and list it in `THIRD_PARTY.md`.
