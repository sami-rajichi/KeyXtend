# Compare over several texts, and a Voice panel that stays put

- **Date:** 2026-12-11
- **Status:** Approved by the owner, 2026-12-11, with its plan.
- **Part of:** P13.5, added during its hands-on test.
- **Builds on:** the [voice typing design](2026-11-10-voice-typing-design.md) ("Compare models") and the [voice models design](2026-12-10-voice-models-design.md).

## Why

- Compare today has one text per language, and one text says little about which model suits the owner's voice.
- The owner wants several kinds of text, with each model's results adding up, before naming each language's default.
- While the owner dictates with the Voice panel open, the panel shrinks; after the dictation it can jump to the bottom centre of the screen.

## Goals

- Five ready texts per language (English, French, Arabic), each a different kind.
- The owner picks one text per run, and a Summary adds up each model's results over every text read.
- A short note on Compare says that a model on this PC must be downloaded before it can be compared.
- The Voice panel keeps its size and place while a dictation runs.

## Non-goals

- No new factors: words wrong, wait and memory stay as they are (owner, 2026-12-11).
- No texts the user types in.
- No change to how a model is picked for dictation.

## Approaches (picked by the owner, 2026-12-11)

- **Texts:** five ready texts per language (picked), rather than ready texts plus the user's own.
- **Run shape:** pick one text per run and add the results up (picked), rather than reading all five in one round.

## Decisions

1. **Texts.** Each language has five texts, in its translation file, each with a short kind title.
   - Numbers in a text are digits from 0 to 10 standing alone, so the scorer counts "2" and "two" as the same word.
   - The first text is today's text, so the numbers already kept count as that text.
2. **Picking.** Compare's first page lists the five texts on one page. Tapping a row picks that text and shows it in full to read. When Compare opens, the first text not yet read is picked.
3. **Summary.** A Summary button on Compare opens a paged list of the models that read at least one text in this language.
   - Each row shows the model's words wrong over all its texts, of the words in them, then its mean wait, its largest memory, and how many of the five texts it read.
   - Rows sort by the share of words wrong, then by the wait.
   - Each model keeps only its latest result for each text, so reading a text again replaces that result.
   - Only these numbers are kept, never the recording or the texts written.
4. **Note.** Compare shows one line, "To compare a model on this PC, download it first on the Models page.", while a model on this PC that knows the language is not downloaded.
5. **The panel stays put.**
   - The panel is placed once, above the spot the bar takes (its widest and tallest), whether or not the bar shows.
   - A bar that shows, grows, adds its warning line or goes away never moves or shrinks the panel.
   - Only a keyboard move, resize, show or hide, or a display-scale change places it again.

## The texts

English:
1. Everyday: The evening train leaves at a quarter past seven. Please bring a warm coat, two sandwiches and the blue umbrella, because the weather on the coast changes quickly.
2. Names and places: Last spring, Amira and Julian drove from Edinburgh to Marseille, then took the ferry to Tunis to visit their friend Doctor Haddad.
3. Numbers: Please book 2 rooms for 3 nights and add 1 extra bed. We arrive in the evening with 4 bags and 10 boxes.
4. A question: Could you call me back tomorrow morning, before ten? If you cannot, send me a short message, and I will read it after lunch.
5. Technical words: Open the settings, turn on Bluetooth, pair the wireless keyboard, and restart the laptop if the cursor freezes.

French:
1. Quotidien : Le train du soir part à sept heures et quart. Prenez un manteau chaud, deux sandwichs et le parapluie bleu, car le temps change vite sur la côte.
2. Noms et lieux : Au printemps dernier, Amira et Julien sont allés de Bordeaux à Marseille, puis ont pris le bateau pour Tunis afin de rendre visite au docteur Haddad.
3. Nombres : Réservez 2 chambres pour 3 nuits et ajoutez 1 lit d’appoint. Nous arrivons le soir avec 4 valises et 10 cartons.
4. Une question : Pourriez-vous me rappeler demain matin, avant dix heures ? Sinon, envoyez-moi un court message, je le lirai après le déjeuner.
5. Mots techniques : Ouvrez les paramètres, activez le Bluetooth, associez le clavier sans fil, puis redémarrez l’ordinateur portable si le curseur se fige.

Arabic:
1. الحياة اليومية: يغادر قطار المساء في السابعة والربع. يُرجى إحضار معطف دافئ وشطيرتين والمظلة الزرقاء، لأن الطقس على الساحل يتغير بسرعة.
2. أسماء وأماكن: في الربيع الماضي، سافر يوسف وأميرة من صفاقس إلى الدار البيضاء، ثم ركبا الطائرة إلى القاهرة لزيارة الدكتور حداد.
3. أرقام: احجز 3 غرف لمدة 5 ليالٍ، وأضف سريرًا إضافيًا واحدًا. سنصل مساءً مع 4 حقائب، ومعنا أيضًا 10 صناديق.
4. سؤال: هل يمكنك أن تتصل بي غدًا صباحًا قبل الظهر؟ وإن لم تستطع، فأرسل لي رسالة قصيرة، وسأقرؤها بعد الغداء.
5. كلمات تقنية: افتح الإعدادات، وشغّل البلوتوث، ثم اربط لوحة المفاتيح اللاسلكية، وأعد تشغيل الكمبيوتر المحمول إذا توقف المؤشر.

## Edge cases

1. A language with no texts keeps today's free-speech Compare and has no Summary.
2. Numbers kept before this change count as the first text.
3. A model the table no longer offers drops out of the Summary.
4. While a run is under way, the text cannot change.
5. With no text read yet, the Summary says so in one line.
6. With the keyboard hidden, the panel sits above the bar's spot at the bottom centre and stays there.
7. Arabic mirrors the list and the Summary, as every page does.

## Left to the builder

- Where the kind titles and the count of texts live (translation files and a table, never code).
- How the kept numbers name their text, as long as older files still load.

## As built

The texts, Summary and note, 2026-12-11.

- **Where the texts live.** Each language's texts and kind titles are `read-text`, `read-text-2` and on, and `read-kind`, `read-kind-2` and on, in its voice translation file. The count is how many places have both; no code holds a number.
- **Who knows the count.** The hub reads the files and tells the module each UI language's count with the rows, at its start and as a panel opens. The module picks, so the pick and the kept numbers stay in one place.
- **The pick.** It is set when Compare opens and when the list's language changes: the first text with no kept result in that language, else the first. Compare again keeps it, and a tap during a run or on the results changes nothing.
- **Start.** The click carries the text's place, and the hub adds the words the page showed. The module refuses a place past the list, or one whose words are empty.
- **The list.** The five texts show as filter chips by their kind titles, in one wrapping row above the read box. Five full rows would not fit on one page beside the read box and the models. The picked chip is filled and checked, and while a run records the chips dim and hold still.
- **Room.** To keep Compare's page within a list's height with the texts and a full page of models, the ticked count, and the ask to read during a run, moved to the footer line beside Start or Cancel. The read box also takes the note band's padding above and below, which leaves room for other fonts.
- **Kept numbers.** The first text's results stay in `scores`, in the form older builds read. The other texts' results go to `score-texts` beside it, which older builds never open, as the checks' languages did (ADR-0052). A file without `score-texts` loads as the first text only. Each model keeps its latest result per language and text, and one without numbers never replaces one with them.
- **The note.** It is a band above the read page, as Compare's send warning is, with the download icon, and the panel grows by its height while it shows. It counts the models of the list's language's order that fit this PC and are not downloaded; one too large for this PC never asks. It hides during a run.
- **The Summary.** A button beside Start, and beside Compare again on the results, opens it in Compare's place and lets go of the search line; Back returns to the page it left, ticks and text kept. Each row adds up the latest counted result per text of a model the language's order still offers, or of the user's own file still in the folder, named by its file after them, with the texts read under its name; rows sort by share wrong, then mean wait, then that place.

The panel's place, 2026-12-11.

- **The bar's room.** The bar keeps a room (`VoiceBarRoom`), laid out with the bar's own parts: its text width, and the tallest of a key row over a card's warning, a text over a hint, and a note over its acts. Warnings and hints take each look's `room_lines`, 2 and 2 in every look as its own fonts wrap the longest ones. The room takes the taller of both scripts, so it fits an Arabic text under any keyboard and a language switch never changes it. At keyboard size 1 it is 99 Qt units tall in Native, 109 in ET66 and 93 in Dolch.
- **Where the panel goes.** The hub places it by the spot a bar of that room takes, whether or not the bar shows. With the keyboard hidden, that is the bar's own spot at the bottom or top centre.
- **What places it again.** A keyboard move, resize, show or hide, a display-scale change, a new room (the keyboard's size or look), or a new bar place on the Options page. The bar showing, growing or hiding asks nothing.
- **A bar past its room.** No shipped text does this. If one did, the hub moves the panel off the bar (`voice_panel_off`), its size kept, never past the work area's edge gap or over the keyboard, and it stays there until placed again. The panel asks once the loop's turn is done, so a bar that follows the same keyboard change has moved first.
