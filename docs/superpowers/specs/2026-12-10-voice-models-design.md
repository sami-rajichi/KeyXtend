# P13.5 Voice typing models: design

- Decided with the owner on 2026-12-10, after a live check of the model host, the engine's releases and the services' pages (sources at the end).
- It changes the voice typing of [P11](2026-11-10-voice-typing-design.md) and [its cloud part](2026-11-10-voice-cloud-design.md); everything not named here stays as built.
- Lines marked **(designer)** are the builder's calls, which the owner approved with the design on 2026-12-10.

## Why

- Newer dictation models came out after the 2026-11-10 trial, and the owner reads that they do better than some models in the list (Cohere's own figures agree). The owner wants the better ones in place of the old, not beside them.
- The owner uses few cloud accounts and wants new cloud models reachable through the keys already held (OpenRouter, Gemini, AssemblyAI), and services that add nothing gone.
- The model list has grown past easy paging: the owner wants to search it and to filter it by provider.

## Goals

1. Move the engine to transcribe.cpp 0.6.0, which the new models need.
2. Local list: Cohere Transcribe 2.0 and 2.0 Nano replace Cohere Transcribe and Cohere Transcribe Arabic; Nemotron Labs Unified ASR 0.6B replaces Nemotron 3.5 ASR 0.6B; Rumble-2-Flash joins if it passes the owner's test.
3. Cloud list: add Gemini Transcribe 1 (Gemini 3.5 Transcribe stays), Voxtral Small Transcribe 3 and Qwen Audio 3.1 ASR Flash through OpenRouter, and AssemblyAI-STT-3.7 (Universal-3.6 Pro stays); MAI-Transcribe 2.5 replaces MAI-Transcribe 2 on OpenRouter.
4. Cloud services removed: Lemonfox, and the four hidden ones, OpenAI, Mistral, Together AI and DeepInfra.
5. The voice panel's Models page and Compare get a search line and one row of provider chips.

## Non-goals

- GigaAM, Granite, Moonshine and the other models on the host: not asked for now.
- Qwen3.8-Omni-Flash: a chat model that hears sound, not a transcription model; it needs a new request shape, so it waits for its own item.
- Cohere Transcribe 2 through OpenRouter, Grok STT 2.0 and Nemotron 3.5 Transcribe: offered by OpenRouter, not picked.
- Live text while speaking, end-of-turn detection and speaker separation, which 0.6.0 also brings.

## Anti-goals

- A model or service shipped that the owner has not checked by hand (ADR-0050).
- Any change to when the voice leaves the PC: cloud stays off until the user turns a service on (ADR-0047).
- A choice the owner made changed by a side effect, beyond what ADR-0054 already allows.
- A list that needs scrolling, dragging or a right-click (ADR-0008).

## Approaches

**Provider chips.**
- (A) One chip row, All, This PC and each service switched on, replaces today's This PC | Cloud chips.
- (B) This PC | Cloud stays, and the Cloud side gets a second row of service chips.
- The owner picked A: one click reaches any provider, and it costs no extra row.

**Rumble-2-Flash's file.** No official file for the engine exists yet.
- (A) Take the community file made with the engine's own converter, pinned to one revision and SHA-256, and check its weights against Reson8's release.
- (B) Convert the official weights ourselves and publish our own copy, which needs a host and the owner's yes to publish.
- (C) Wait for the engine's makers to publish one.
- The owner picked A, gated by the owner's test; C stays the later path (see 3).

## Decisions

### 1. The engine

- `transcribe-cpp` moves from `=0.4.1` to `=0.6.0`, with `transcribe-cpp-sys` and the new `transcribe-cpp-types` at the versions it pins; `kx-licence-check` and `cargo deny` pass first, and the download waits for the owner's yes.
- Every name the worker's adapter uses still exists in 0.6.0, and the error kinds are unchanged; `RunOptions` gains `transcript_style`, and `ModelOptions` gains `metadata_only`, which the language read (`langs`) uses so it no longer loads a whole model.
- Every model that stays (the three Whisper, Parakeet, Canary, both Qwen3-ASR) reads the shipped check clips again on 0.6.0 with no more words wrong than on 0.4.1; G22 runs on the product, on the processor and on the card.
- The staged install stays within its budget, and the linked library list follows the names 0.6.0 builds.
- If a staying model fails to load on 0.6.0, or gets more words wrong, the build first tries the host's current file for it, measured again; if that fails too, the build stops and asks the owner **(designer)**.

### 2. Local models

- The models table (`models.toml`, ADR-0043) changes rows only; no code learns a model's name.
- New rows take the host's (`handy-computer`) Q8_0 files, as the rows they replace did, at a fixed revision: Cohere Transcribe 2.0 and 2.0 Nano (Apache-2.0, credit Cohere Labs), Nemotron Labs Unified ASR 0.6B (OpenMDW-1.1, credit NVIDIA).
- Each new row's `bytes`, `sha256`, `cpu_mb`, `card_mb` and `langs` come from this PC, measured as P11 measured them (`models.toml`'s header), never copied from a page.
- Removed rows: `cohere-q8`, `cohere-arabic-q8`, `nemotron-0.6b-q8`. Nemotron 3.5 was the only `live` row; Nemotron Labs Unified takes `live` from its own card and run.
- Every row may lead, the new Nemotron included: the owner ended ADR-0043 decision 4's "Nemotron is never a default" (2026-12-10), so the new ADR supersedes that decision.
- Arabic loses its only Arabic-only model; Cohere says both new models beat it on the Arabic leaderboard (19.96 % and 22.29 % words wrong [C1]), and the owner's test decides Arabic's default (7).

### 3. Rumble-2-Flash

- It is Reson8's fine-tune of Qwen3-ASR 0.6B (Apache-2.0, 45 languages including Arabic and French [R1]), so the engine reads it as `qwen3_asr`.
- File: `Rumble-2-Flash-Q8_0.gguf` from `nicolamanzini/Rumble-2-Flash-transcribe-cpp-GGUF` at revision `16579a78`, 557,329,984 bytes, made from `Reson8/Rumble-2-Flash` at `95bd5f9` with the engine's converter [R2]. Its `credit` is Reson8 and its `origin` Reson8's page; THIRD_PARTY.md also names the repackaging.
- **Weights check:** before the row joins, each tensor of the file is compared with Reson8's official weights at `95bd5f9` and must match within Q8_0 rounding. The result is recorded in P13.5's item notes as text; the check's tools and downloads leave nothing behind.
- **Numbers:** its maker says the plain engine writes numbers as words, so the build tries the engine's number switch (`itn`) and `transcript_style` on it.
- If one gives digits, the row turns it on through a table field, so no code names the model; otherwise the owner's test judges the words.
- It joins only if it passes the weights check and the owner's test. If an official file for the engine appears, the row moves to it in a later item; P13.5's item notes say so.

### 4. Cloud services

- The services tables change rows only, each fact read on the service's own pages on the day noted.
- **Gemini:** `gemini-transcribe-1` joins beside Gemini 3.5 Transcribe, if Google's own Gemini API (the address the row already uses) offers it; otherwise it waits, with a note in the item file.
- **OpenRouter:** adds `mistralai/voxtral-small-transcribe-3-0` and `qwen/qwen-audio-3.1-asr-flash`; `microsoft/mai-transcribe-2.5` replaces `microsoft/mai-transcribe-2`. Each model's keep-nothing standing (`keeps`) comes from OpenRouter's ZDR list on the day read.
- **AssemblyAI:** AssemblyAI-STT-3.7 joins beside Universal-3.6 Pro, if the Sync API the row uses takes it; otherwise it waits, with a note.
- **Removed:** the rows `lemonfox`, `openai`, `mistral`, `together` and `deepinfra`, their facts, card texts and translations. Code that only those rows used goes too; the `offered` and `untested` flags stay for future rows.
- Every new cloud model is checked with the owner's own key before it is offered (ADR-0050).

### 5. Search line and provider chips

- The Models page and Compare share one find row, built once: a search line over one row of chips.
- **Chips:** All, This PC, then one chip for each service switched on, in the Cloud page's order. The chosen chip is filled, as the panels' filters are; This PC and All take the place of today's This PC | Cloud chips.
- **Search:** the panels' typed line (ADR-0040): a click on it aims the keyboard's letters at it, and the list narrows as each letter comes. A model matches when its shown name, its maker (`credit`) or its service's name contains the typed text, in any case; Arabic-Indic digits match plain digits.
- **The list keeps its language while the line is aimed** (owner, 2026-12-10): model names use Latin letters, so a user on an Arabic layout switches to a Latin one to type.
- While the line is aimed, the list stays on the language it showed when the line was clicked, and the panel's own words follow the layout as today. Once the line is no longer aimed, the list follows the layout in front again.
- The search and the chip filter the same list the page shows today for the language in front; they never add a model that cannot serve that language.
- Any change to the chip or the text goes back to the list's first page. A search with no match says so, with the language's name.
- Under This PC, the page shows today's local lines (the best model's note, the slow-PC line, the folder line, the folder question); under All it shows the local rows in the language's order, then each service's models in the Cloud page's order.
- **Opening:** the Models page opens on the chip of the language's current choice (This PC for a local one, its service for a cloud one), at the page that holds it, as today's opening finds a cloud pick **(designer)**.
- Today's Cloud-side lines (cloud off, no service switched on) show under All, where the cloud rows would be; a choice waiting for a service that is Off shows under All, marked as today, since an Off service has no chip **(designer)**.
- The chip and the text last while the panel is open, as the Clipboard panel's do **(designer)**.
- **Compare ticks local models too** (owner, 2026-12-10): every downloaded local model starts ticked each time Compare opens, so a run works as today until the user unticks one; only ticked models run, local and cloud alike, and a run needs one tick at least. The find row narrows the ticking list; the results table lists what ran.
- The typed text is never logged, stored or sent; it is held as typed text is (`Redacted`).
- All the chips stay reachable without scrolling: if they do not fit one row, the row pages as the panel's lists do **(designer)**.
- **Mock-up first:** `design/voice-bar.html` draws the find row on both pages, in the three themes and in Arabic, and the owner sees it before any QML.

### 6. Removed rows: choices, keys and files

- A language whose saved choice is a removed model or service goes back to that language's default, and the settings notice names it: ADR-0054's start-up repair already drops a choice the table no longer offers.
- At start, the sealed key of any service the table no longer has is wiped, as is its parked entry. Nothing is sent to that service, ever.
- A downloaded file of a removed model stays in the models folder, listed as another file that may know the language, with Delete, as any unknown file is today. A partial download of a removed row is deleted at start, since it can never finish **(designer)**.
- History keeps each text's model name as it was.

### 7. Orders and the owner's test

- Before the owner's test, each new row takes the place of the row it replaces in every order, Nano right after Cohere 2.0, and Rumble right after Qwen3-ASR 0.6B; Arabic's default is Cohere Transcribe 2.0 until the test **(designer)**.
- The owner reads Compare's set text in English, French and Arabic with the new local models ticked beside the current defaults.
- After the test, the owner names each language's default, any model allowed (owner, 2026-12-10); the rest follow fewest words wrong, ties to the shorter wait, as on 2026-11-14. The orders' `tested` dates move to that day.
- The general order names every row once, ranked as before.

## Edge cases

- A dictation or download running when the owner updates: the update needs a restart, so the start-up repair handles both.
- The chip of a service turned Off while chosen: the choice goes back to All.
- A cloud model OpenRouter later drops: the existing unavailable mark and reason apply.
- A card check passed for a removed model counts no more; a new model's first card run checks it again (ADR-0052).
- Arabic on a PC too weak for Cohere 2.0: the slow-PC line points to Nano and the cloud, as today's line points to the cloud.
- Right-to-left: the search line and chips keep their places in Arabic, as the filters do (ADR-0020).

## Tests (test-first)

- Table tests: every row's licence is allowed, every order names only existing rows, and the general order names each once; removed ids appear nowhere.
- Filter tests on the panel's view: each chip, each search match (name, maker, service, any case, Arabic-Indic digits), no match, back to page one, a service turned Off, the opening chip, and the list keeping its language while the line is aimed.
- Compare tests: local models start ticked, only ticked models run, a run with no tick cannot start.
- Start-up repair tests: a removed model's and a removed service's choice go back with the notice; a removed service's key and parked entry are wiped.
- Engine adapter tests stay green on 0.6.0; QML tests for the find row on both pages, in Arabic too.
- G22 on the product and the check clips on every staying model, on the processor and on the card.
- The owner's hands-on test (`kx-windows-manual-test`): Compare in the three languages, each new cloud model with the owner's key, and the find row.

## Calls made for the owner

Approved on 2026-12-10: removed choices go back to the language's default with the notice; removed services' keys are wiped; downloaded files of removed models stay, with Delete; the owner's Compare test sets each language's order.

## Left to the builder

- The ADR this needs: one new ADR records the dropped services with their key wipe, the find row replacing This PC | Cloud, Compare's local ticks, and the end of ADR-0043 decision 4.
- The weights check's method, as long as it adds no tool to this PC without the owner's yes and leaves nothing behind.
- How the find row's component is shared between the Models page and Compare, and its theme tokens, all from existing panel tokens where they exist.

## Sources (read 2026-12-10)

- [C1] Cohere, "Transcribe 2" (cohere.com/blog/transcribe-2) and its docs (docs.cohere.com/docs/transcribe).
- [R1] Reson8's model card (huggingface.co/Reson8/Rumble-2-Flash); SiliconANGLE, 2026-11-18.
- [R2] The community file's card (huggingface.co/nicolamanzini/Rumble-2-Flash-transcribe-cpp-GGUF).
- [E1] transcribe.cpp releases and commits v0.4.1 to v0.6.0 (github.com/handy-computer/transcribe.cpp); docs.rs for 0.6.0.
- [H1] The host's model list (huggingface.co/handy-computer), with each new repository's card.
- [G1] Google, "Gemini Transcribe 1" (blog.google), 2026-12-10, and Google Cloud's model page.
- [O1] OpenRouter's transcription catalogue (`/api/v1/audio/transcriptions/models`).
- [A1] AssemblyAI, "AssemblyAI-STT-3.7" (assemblyai.com/blog/assemblyai-stt-3-7-research), 2026-11-18.

## As built (P13.5, 2026-12-11)

Where the build settles or departs from the text above, one or two sentences each, before the owner's hands-on test. ADR-0072 holds the decisions, and the [item notes](../../items/P13.5.md) the numbers.

### Engine and models

- **Engine 0.6.0.** The language read loads a file's header alone (`metadata_only`). Qwen3-ASR 0.6B on the processor and 1.7B on the card each got one more Arabic word wrong, with no newer file on the host, so the build stopped and asked: the owner kept 0.6.0, and the Compare test ranks Qwen.
- **New rows.** Their sizes, SHA-256, memory and languages come from this PC through the model trial (`g22 bench --model`). Card memory is the worker's own dedicated card memory while it holds the model, read from the system's counters, as the engine sees only its own process.
- **Rumble-2-Flash** passed the weights check bit for bit. The engine gives its family no number or transcript-style switch, so no table field turns digits on, and the owner's test judges its numbers.
- **Rumble's credit** reads "Reson8 (built on Qwen3-ASR by Alibaba Cloud)", not Reson8 alone, as its card names Qwen3-ASR-0.6B as the base model [R1]. The find row matches the credit, so a search for Qwen or Alibaba finds Rumble too.
- **Orders.** Every row may lead, so the table's `lead` field is gone. After Compare over the set texts (2026-12-12), the owner made Cohere Transcribe 2.0 Nano the default in every language it knows but French, and the rest keep their 2026-11-14 ranking and `tested` date, as not every model was tested. French keeps Parakeet, as Nano got 3 of 16 French words wrong in the G22 check.
- **A removed row's partial download.** The table lists the removed rows' files (`left`), and the start deletes only a `.part` file of a listed one. Deleting every `.part` file no row names would also delete another program's paused download in the models folder.

### Cloud

- **Added:** Gemini Transcribe 1, and on OpenRouter Voxtral Small Transcribe 3 and Qwen-Audio-3.1-ASR Flash; MAI-Transcribe 2.5 replaces 2. No host keeps nothing for Qwen-Audio, so keep-nothing makes it unavailable, with its reason.
- **AssemblyAI-STT-3.7 waits:** on 2026-12-10 the Sync API documented only Universal-3.6 Pro.
- **No new wipe.** The start-up repair and the key sweep already drop a removed row's entries, picks and sealed keys; tests now pin them on the real leavers.
- **Kept with no user:** the upload form's `region` code and `list` field, as tested wire fields a later row may need.

### The find row

- **Each page its own.** Models and Compare draw the same find row, but each keeps its own chip, text and aim, so narrowing one never hides models on the other. Compare's starts on All each time the panel opens.
- **Opening and lasting.** Only the first Models opening after the panel opens takes the choice's chip and its row's page; later openings keep the user's chip and text, and the panel's close resets both. This joins "Opening" with "the chip and the text last while the panel is open", as the approved mock-up does.
- **A way to a row empties the search.** The bar's Download, and Back from the drives or a made folder while a first download waits, show This PC with the search emptied and the line let go, so the row being downloaded shows without a search. A folder made for a download asked on the Models page keeps the aim and the held language, as that row came from the held list.
- **Matching.** Local rows match on name and maker (`credit`), cloud models on name and service, and other files on file name, as the services table has no maker. Custom's models are found by model name only, since the panel names Custom in the user's language.
- **Chips.** A service's chip shows only while cloud is on and the service is On. The chips page with their own Back and Next, and the search takes up to `[voice] find_max` bytes.
- **Aim.** A second click, Enter, a page change or the panel's close lets the line go. A press on a line the module still aims at, after the keys left the panel, only brings the keys back, so one click always works.
- **Keys.** The keyboard gave the Voice panel's keys only to its private lines, so it now gives them to the aimed search too, never Esc; without that, every letter went to the app. Letters, Space, Backspace, Delete and a chip's word edit at the caret, Left and Right follow the text's reading direction, and Up, Down and Paste do nothing there.
- **No bidi marks.** The typed text sits in the no-match sentence as it is, not isolated as the mock-up drew, since ADR-0022 keeps texts free of bidi marks.
- **Cloud band.** Under All, the cloud-off or none-on band takes a row's place only while nothing is typed, and the paging counts it. The Models page's "Listed" band is gone, as the mock-up draws none.

### Compare

- **Ticks.** Every ready local model starts ticked each time Compare opens from outside its steps or its list's language changes, and Start dims with none ticked. A local model that becomes ready after Compare opens starts unticked.
- **A run keeps its language.** A run's results, the language they name and Use act for the plan's language, whatever the line or the layout does after Start, so a result never lands on another language. Start lets the find line go, since no line shows during the run or its results, and a click on it does nothing until they end.
- **After Rerun or Cancel** the list keeps the run's language and ticks until Compare is left, the panel closes or the line is aimed again, as the user most likely runs that language again.
