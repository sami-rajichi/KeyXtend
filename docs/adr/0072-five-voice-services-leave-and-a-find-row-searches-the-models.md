# 72. Five voice services leave, and a find row searches the models

- **Date:** 2026-12-11
- **Status:** Accepted (2026-12-11), from the P13.5 design the owner approved on 2026-12-10. Supersedes ADR-0043 decision 4's "Nemotron stays listed but is never a default" and its Arabic default, as decision 3 replaces that row; and ADR-0050's Lemonfox in decision 1 and its hidden rows in decision 2. ADR-0050's rule stands: a row is offered only when the owner can test it by hand, and one the owner cannot test stays hidden. Adds a find line to ADR-0049's lines: Enter lets it go, and Up and Down do nothing there. ADR-0022 and ADR-0054 stand.

## Context

- Newer dictation models came out after P11's trial, and they need `transcribe-cpp` 0.6.0. The owner wants the better ones in place of the old, not beside them ([design](../superpowers/specs/2026-12-10-voice-models-design.md)).
- Lemonfox adds nothing the other services lack. OpenAI, Mistral, Together AI and DeepInfra stayed hidden, as the owner cannot test them by hand (ADR-0050).
- The Models page's This PC | Cloud switch left long lists to page through, with no way to search them.

## Decision

1. **Five services leave.** Lemonfox, OpenAI, Mistral, Together AI and DeepInfra leave the services table, with the texts and code only they used. The `offered` and `untested` flags stay for later rows.
2. **The start cleans up after them.** ADR-0054's start-up repair drops their entries, parked entries and picks, and the picks of the local rows that left (decision 3) and of OpenRouter's MAI-Transcribe 2, which 2.5 replaces. The settings notice names each, and each language goes back to its local default. The sweep that deletes the sealed keys of rows no longer offered deletes theirs, except in a hidden run.
3. **Local rows leave and come.** Cohere Transcribe 2.0 and 2.0 Nano replace Cohere Transcribe and Cohere Transcribe Arabic, and Nemotron Labs Unified ASR 0.6B replaces Nemotron 3.5 ASR 0.6B. Rumble-2-Flash joins, and the engine moves to `transcribe-cpp` 0.6.0.
   - A removed model's downloaded file stays in the models folder as another file, with Delete.
   - The models table lists the removed rows' files (`left`). At start, a partial download of a listed file is deleted, and any other `.part` file stays.
4. **Every model may lead.** This ends ADR-0043 decision 4's rule for Nemotron. The owner names each language's default after a Compare test, and the orders follow.
5. **A find row replaces This PC | Cloud.** The Models page and Compare show a search line over one row of chips: All, This PC, then each service switched on, in the Cloud page's order. The chips page if they do not fit.
   - A model matches when its shown name, its maker or its service's name holds the typed text, in any case. Arabic-Indic digits match plain digits through the shared fold table (ADR-0034).
   - Each page keeps its own chip and text while the panel is open, and any change goes back to page one.
   - A way to a row, such as the bar's Download, shows This PC with the search emptied.
6. **The list keeps its language while the line is aimed.** A click aims the line and holds the list's language. A second click, Enter or a page change lets it go.
   - The module never learns the keyboard's aim. So a press on a line it aims at, after the keys left the panel, only brings the keys back, and one click is always enough.
   - The typed text sits in its sentence with no bidi marks, as ADR-0022 requires.
7. **The keyboard types into the search.** The keyboard gives the Voice panel's keys to an aimed search line as to a private one, never Esc. Prediction treats it as the clipboard's search line: words are offered, and nothing typed is learned (ADR-0040 decision 6).
8. **Compare ticks local models too.** Every ready local model starts ticked each time Compare opens. Only ticked models run, local or cloud, and with none ticked Start does nothing.
   - A run's results, the language they name and Use act for its plan's language. That language stays after Rerun or Cancel until Compare is left.
9. **The cloud band is a row.** It shows under All only, while cloud is off or no service is on and nothing is typed, and the paging counts it. The Models page's "Listed" band is gone.

## Consequences

- One click reaches any provider, and a typed name narrows either page without hiding models on the other.
- Arabic loses its only Arabic-only model; the owner's Compare test names its default.
- Nothing is ever sent to a removed service, and its sealed key goes at the first start after the update that is not a hidden run.
- The shared fold's Arabic-Indic digits also reach the Clipboard's search and Quick-fill's search and A-to-Z order. Prediction is unchanged, as it never learns a word that holds a digit.
- The upload form keeps its `region` code and its `list` field with no shipped row using them. Both are tested wire fields that a later row may need.
- Known limits: a Custom service's models are found by model name only, as the panel names Custom in the user's language. A local model that becomes ready after Compare opens starts unticked.

## Alternatives

- **This PC | Cloud with a second row of service chips:** one more row on both pages, for no gain over one chip row; refused by the owner.
- **A new wipe for the leavers:** the start-up repair and the key sweep already handle a row that leaves, and tests now pin them on the real leavers; not built.
- **Delete every `.part` file no row names:** it could delete another program's paused download in the models folder; refused.
- **Bidi isolates around the typed text,** as the mock-up drew: they break ADR-0022; refused.
