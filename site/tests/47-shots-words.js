// The stand-ins of the chapter Word suggestions: the row of words above the keys in each of its states, and its rows of Settings.

Object.assign(SIGNS, {
  list: "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-14a2 2 0 0 1 2-2zM7 8h10M7 12h10M7 16h6",
  lock: SIGNS["lock-pc"],
  forget: SIGNS["delete-all"],
  pause: "M8 5v14M16 5v14",
  at: "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8",
  grip: "M9 6v.01M9 12v.01M9 18v.01M15 6v.01M15 12v.01M15 18v.01",
});

// Made-up words that the row could show: after three letters, and after a space.
const WORDS = {
  en: { begun: ["garden", "garlic", "garage"], next: ["is", "and", "in", "with"] },
  fr: { begun: ["jardin", "jardins", "jarre"], next: ["est", "et", "de", "avec"] },
  ar: { begun: ["حديقة", "حديث", "حديد"], next: ["في", "من", "على", "مع"] },
};
const ENDINGS = ["example.com", "example.org"];
const [CHIP_TOP, CHIP_HIGH] = [20, 28];

// The row above the keys from its left end, with `chips` of a word, or a bar of some width for it, and a sign each, and the
// first line of keys. The pointer rests on the chip `on`. Gives the chips' boxes.
function rowOver(kit, chips, on = 0) {
  const { pen, tones } = kit;
  ground(kit);
  signAt(kit, "grip", 20, CHIP_TOP + CHIP_HIGH / 2, 16, tones.ink);
  for (let x = 10; x < kit.wide; x += 46) flatCap(kit, [x, 56, 42, 40]);
  let x = 40;
  const boxes = chips.map(([word, sign, wide = 84]) => {
    const said = word ? pen.measureText(word).width : wide;
    const box = [x, CHIP_TOP, said + (sign ? 42 : 24), CHIP_HIGH];
    plainBox(kit, box, tones.key, 8);
    const [from, y] = [x + (sign ? 30 : 12), CHIP_TOP + CHIP_HIGH / 2];
    if (sign) signAt(kit, sign, x + 16, y, 14, tones.ink);
    if (word) sayAt(kit, word, from + said / 2, y, "center");
    else bar(kit, from, y, said);
    x += box[2] + 6;
    return box;
  });
  if (on !== null) arrow(kit, boxes[on][0] + boxes[on][2] - 10, CHIP_TOP + 17);
  return boxes;
}
// All chips with a little ground around them, so that a number at their corner hides no sign, and the first one.
const rowAndFirst = ([first, ...others]) => ({ row: [first[0] - 4, first[1] - 4, others.at(-1)[0] + others.at(-1)[2] - first[0] + 8, first[3] + 8], first });
const rowPicture = (chipsOf, marksOf = rowAndFirst, on = 0, by = 1.15) =>
  ({ size: [368, 74], by, each: true, draw: (kit) => marksOf(rowOver(kit, chipsOf(kit.lang), on)) });
const signed = (sign) => (word) => [word, sign];

// A row that is a button.
function pusher(kit, end, y) {
  const box = flatCap(kit, [end - 92, y - 19, 92, 38]);
  bar(kit, box[0] + 20, y, 52);
  return { from: box[0], marks: { button: box } };
}

Object.assign(PICTURES, {
  "words-keyboard": { size: [368, 117], by: 1, each: true, draw: (kit) => {
    PICTURES["mouse-keyboard"].draw(kit);
    for (let n = 0; n < 5; n += 1) {
      plainBox(kit, [20 + n * 30, 7.5, 27, 11], kit.tones.key, 3);
      bar(kit, 26 + n * 30, 13, 15);
    }
    return { row: [20, 7.5, 147, 11] };
  } },
  "words-row-finish": rowPicture((lang) => WORDS[lang].begun.map(signed(null))),
  "words-row-next": rowPicture((lang) => WORDS[lang].next.map(signed(null))),
  "words-row-endings": rowPicture(() => ENDINGS.map(signed("at"))),
  // The site holds no address, so the known ones are bars here.
  "words-row-known": rowPicture(() => [[null, "at"], [null, "at"]], undefined, 0, 1),
  "words-row-forget": rowPicture((lang) => [...WORDS[lang].begun.map(signed("forget")), [null, "close-tab", 36]], (chips) => rowAndFirst(chips.slice(0, -1)), 0, 0.92),
  "words-row-lock": { size: [368, 74], by: 0.833, each: true, draw: (kit) => {
    const [fill] = saidOn(kit.lang, "words-password");
    ground(kit);
    const [note, chip] = rowOver(kit, [[null, "lock"], [fill, "fill"]], null);
    return { lock: note, fill: chip };
  } },
  "words-menu": rowPicture(
    (lang) => [[saidOn(lang, "words-forget")[0], "forget"], ...saidOn(lang, "words-pause").slice(0, 2).map((name, n) => [name, ["pause", "power"][n]]), [null, "close-tab", 36]],
    ([forget, pause, off]) => ({ forget, pause, off }),
    null,
    0.92,
  ),
  "words-menu-button": { size: [176, 104], by: 1.692, draw: (kit) => {
    ground(kit);
    const button = flatCap(kit, [38, 10, 30, 28], "list");
    for (const [n, sign] of ["less", "more"].entries()) flatCap(kit, [74 + n * 36, 10, 30, 28], sign);
    for (const x of [-10, 32, 74]) flatCap(kit, [x, 48, 38, 40]);
    arrow(kit, button[0] + 23, button[1] + 18);
    return { button };
  } },
  "words-settings-words": lineOf("words-ending"),
  "words-settings-rows": { size: [368, 136], by: 0.836, each: true, draw: (kit) => {
    const [, , endings] = saidOn(kit.lang, "words-ending");
    const [chips, opens] = rowsAt(kit, [[saidOn(kit.lang, "words-ending-2").at(-1), stepper], [endings, opener]]);
    return { chips: chips.time, endings: opens.card };
  } },
  "words-settings-typed": { size: [368, 182], by: 0.836, each: true, draw: (kit) => {
    const { wide, tones, lang } = kit;
    ground(kit);
    const line = [1, 14, wide - 2, 54];
    plainBox(kit, line, tones.key);
    signAt(kit, "at", 26, 41, 18, tones.ink);
    sayAt(kit, ENDINGS[0], 48, 41);
    for (const y of [90, 114]) bar(kit, 17, y, 150);
    const add = flatCap(kit, [wide - 137, 168, 128, 40], null, true);
    sayAt(kit, saidOn(lang, "words-ending").at(-1), add[0] + 64, 188, "center", tones.litInk);
    return { line, add };
  } },
  "words-settings-learn": { size: [368, 136], by: 0.836, each: true, draw: (kit) => {
    const [on, learn] = rowsAt(kit, [[null, toggle], [null, toggle]]);
    return { on: on.switch, learn: learn.switch };
  } },
  "words-settings-folder": { size: [368, 136], by: 0.836, each: true, draw: (kit) => {
    const [, , folder, quit] = saidOn(kit.lang, "words-empty");
    const rows = rowsAt(kit, [[folder, pusher], [quit, pusher]]);
    arrow(kit, rows[0].button[0] + 70, rows[0].button[1] + 24);
    return { folder: rows[0].button, quit: rows[1].button };
  } },
});
