// The stand-ins of the chapter Type: keys from near, the keyboard with capitals and in another language, and the rows of
// Settings that belong to typing.

// What a click with Shift gives: the first row where the letters become capitals, and all rows in Arabic, whose marks stand
// on a dotted circle.
const ABOVE = { en: "~!@#$%^&*()_+", fr: "³1234567890°+" };
const ABOVE_ARABIC = ["ّ!@#$%^&*()_+", "ًٌَُ`÷×؛<>{}|", "ٍِ][أـ،/:\"~", "|~ْآ'،.؟,.؟"];
const onCircle = (sign) => (/\p{M}/u.test(sign) ? `◌${sign}` : sign);
function capitals(lang) {
  const { rows } = LETTERS[lang];
  const shifted = lang === "ar" ? ABOVE_ARABIC.map((row) => [...row].map(onCircle)) : [ABOVE[lang], ...rows.slice(1).map((row) => row.toUpperCase())];
  return { ...LETTERS[lang], rows: shifted };
}
// A few keys that carry a second or third sign, with those signs.
const SIGNED = { en: [["1", "!"], ["2", "@"], ["3", "#"]], fr: [["é", "2", "~"], ["\"", "3", "#"], ["'", "4", "{"]], ar: [["1", "!"], ["2", "@"], ["3", "#"]] };
// The keyboard one comes to with one click on the right side of the language key.
const NEXT = { en: "fr", fr: "ar", ar: "en" };

// Three keys from near: the sign one types now, the one above it, and the one at the bottom right.
const nearSigns = (kit) => {
  const { tones, lang } = kit;
  ground(kit);
  const boxes = SIGNED[lang].map(([now, above, third], n) => {
    const box = flatCap(kit, [6 + n * 36, 14, 33, 32]);
    const [x, y] = box;
    wordOn(kit, now, x + 16.5, y + 18, 15, tones.ink);
    wordOn(kit, above, x + 7, y + 8, 9, tones.ink);
    if (third) wordOn(kit, third, x + 26, y + 25, 9, tones.ink);
    return [x + 2, y + 2, 10, 11];
  });
  return { sign: boxes[1] };
};

// The three designs of the language key, each a card with its name and what it does.
function designs(kit) {
  const { tones } = kit;
  ground(kit);
  return Object.fromEntries(["carousel", "cycle", "list"].map((name, n) => {
    const card = [4 + n * 146, 5, 142, 218];
    plainBox(kit, card, tones.key, 8);
    plainBox(kit, [card[0] + 26, 20, 90, 36], tones.soft, 5);
    const said = { carousel: ["ع", "EN", "FR"], cycle: ["EN"], list: ["EN"] }[name];
    said.forEach((one, at) => wordOn(kit, one, card[0] + 71 + (at - (said.length - 1) / 2) * 27, 38, at === 1 || said.length === 1 ? 14 : 10, tones.ink));
    for (const [wide, y] of [[60, 78], [116, 100], [92, 115]]) bar(kit, card[0] + 14, y, wide);
    return [name, card];
  }));
}

Object.assign(PICTURES, {
  "type-capitals": { size: [368, 117], by: 1, each: true, draw: (kit) => marksOf(boardIn(kit, { lit: "shift", letters: capitals(kit.lang) }), "main") },
  "type-end": { size: [176, 164], by: 1.9, each: true, draw: (kit) => marksOf(boardIn(kit, { at: [204.4, 19.5] }), "enter", "bksp", "right") },
  "type-caps": partOf([4.5, 50], "caps", ["caps"], { lit: "caps", off: [9, 1] }),
  "type-signs": { size: [176, 104], by: 1.5, each: true, draw: nearSigns },
  "type-altgr": partOf([197, 78], "altgr", ["altgr"], { lit: "altgr", off: [3, 2] }),
  "type-lang-key": partOf([52, 82.5], "lang", ["lang", "langBack", "langNext"], { off: [9, 2] }),
  "type-other": { size: [368, 117], by: 1, each: true, draw: (kit) => marksOf(boardIn(kit, { letters: LETTERS[NEXT[kit.lang]] }), "main") },
  "type-c-key": partOf([52, 60], "c", ["c"], { off: [2, 2] }),
  "type-hold": partOf([232, 12], "bksp", ["bksp"], { lit: "bksp", off: [10, 1] }),
  "type-langkey": { size: [368, 192], by: 0.833, each: true, draw: designs },
  "type-repeat-rows": settingRows("type-hold", [["wait", -2, stepper], ["speed", -1, stepper]]),
});
