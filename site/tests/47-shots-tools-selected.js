// The stand-ins of the chapter Selected text: the small keys under marked text, the key after its click, the question before
// the first translation, and two rows in Settings.

Object.assign(SIGNS, {
  copy: "M9 9h12v12H9zM5 15H3V3h12v2",
  paste: "M8 5H5v16h5M16 5h3v5M8 3h8v4H8zM21 16h-9M15 13l-3 3 3 3",
  languages: "m5 8 6 6M4 14l6-6 2-3M2 5h12M7 2h1M22 22l-5-10-5 10M14 18h6",
  tick: "M20 6 9 17l-5-5",
});

// The made-up texts: one before, in and after what is marked, and one that is not finished; then the app's words that no step
// names, the languages by their own names.
const LANGUAGES = ["English", "Français", "العربية", "Deutsch"];
const SELECTED = {
  en: { line: ["Please bring ", "bread and milk", " on Friday."], begun: "Thank you for your letter. ", later: "Later" },
  fr: { line: ["Merci d’apporter ", "du pain et du lait", " vendredi."], begun: "Merci pour votre lettre. ", later: "Plus tard" },
  ar: { line: ["أحضر من فضلك ", "الخبز والحليب", " يوم الجمعة."], begun: "شكرًا على رسالتك. ", later: "لاحقًا" },
};
// The small keys from left to right: each with its sign and its name, as the lessons' steps have it.
const smallKeys = (lang) => {
  const named = (page, at) => namesIn(lang, page).at(at);
  return [["copy", "copy", named("selected-copy", 0)], ["cut", "scissors", named("selected-copy", 1)], ["paste", "paste", named("selected-replace", -1)], ["translate", "languages", named("selected-translate", 0)]];
};
// How high a small key is, how far the next one stands, how far a key's words stand from its sides, how large its sign is,
// and how far under the keys the middle of a number stands, in units of the page.
const SMALL = { high: 27, gap: 3.5, side: 8.5, sign: 11, under: 12.5 };

// The small keys `keys` on their plate from `x`, `y` on, or around `x` if `amid`. A key's mark is the ground under it, where
// its number stands clear.
function smallStrip(kit, x, y, keys, amid = false) {
  const { pen, tones } = kit;
  const wides = keys.map(([, , words]) => pen.measureText(words).width + 2 * SMALL.side + SMALL.sign + 4);
  const long = wides.reduce((sum, wide) => sum + wide + SMALL.gap, SMALL.gap);
  let at = amid ? Math.min(Math.max(x - long / 2, 8), kit.wide - long - 8) : x;
  const bottom = y + SMALL.high + 2 * SMALL.gap;
  const below = bottom + (SMALL.under * kit.rim) / LOOK.fade;
  plainBox(kit, [at, y, long, bottom - y], tones.soft, 5);
  return Object.fromEntries(keys.map(([name, sign, words], n) => {
    const box = flatCap(kit, [at + SMALL.gap, y + SMALL.gap, wides[n], SMALL.high]);
    const middle = y + SMALL.gap + SMALL.high / 2;
    signAt(kit, sign, box[0] + SMALL.side + SMALL.sign / 2, middle, SMALL.sign, tones.ink);
    if (words) sayAt(kit, words, box[0] + box[2] - SMALL.side, middle + 1, "right");
    at += wides[n] + SMALL.gap;
    return [name, [box[0], below, wides[n], 4]];
  }));
}

// A sheet with `parts` on one line, whose middle is at `y`, the second one marked. Gives that one's box.
function markedLine(kit, y, [before, marked = "", after = ""]) {
  const { pen, tones, wide, rtl } = kit;
  const [first, long, full] = [before, marked, before + marked + after].map((words) => pen.measureText(words).width);
  const start = 34;
  const x = rtl ? wide - start - first - long : start + first;
  plainBox(kit, [8, y - 13, wide - 16, 26], tones.key, 2);
  pen.fillStyle = tones.on;
  pen.globalAlpha = 0.3;
  pen.fillRect(x, y - 8, long, 16);
  pen.globalAlpha = 1;
  sayAt(kit, before + marked + after, rtl ? wide - start : start, y, rtl ? "right" : "left");
  return [x, y - 8, long, 16, full];
}

// The toggles of the row about the small keys: one for each of them.
function toggles(kit, end, y) {
  const { pen, tones, lang } = kit;
  let x = end;
  for (const [, , words] of smallKeys(lang).toReversed()) {
    const long = pen.measureText(words).width + 20;
    x -= long;
    plainBox(kit, [x, y - 18, long, 36], tones.lit, 6);
    sayAt(kit, words, x + long / 2, y + 1, "center", tones.litInk);
    x -= 5;
  }
  return { from: x, marks: { keys: [x + 5, y - 18, end - x - 5, 36] } };
}

const besideText = (draw) => ({ size: [368, 112], by: 1.08, each: true, draw });

Object.assign(PICTURES, {
  "selected-strip": besideText((kit) => {
    const { lang } = kit;
    const [x, y, long, high] = markedLine(kit, 32, SELECTED[lang].line);
    return { text: [x, y, long, high], ...smallStrip(kit, x + long / 2, 49, smallKeys(lang), true) };
  }),
  "selected-paste": besideText((kit) => {
    const { pen, tones, lang, rtl, wide } = kit;
    const [, y, , high, long] = markedLine(kit, 32, [SELECTED[lang].begun]);
    const x = rtl ? wide - 34 - long : 34 + long;
    pen.fillStyle = tones.ink;
    pen.fillRect(x - 0.6, y, 1.2, high);
    return { caret: [x - 1, y, 2, high], ...smallStrip(kit, x, 49, [smallKeys(lang)[2]], true) };
  }),
  "selected-done": { size: [176, 104], by: 1.692, each: true, draw: (kit) => {
    const { pen, wide, lang } = kit;
    const words = namesIn(lang, "selected-copy").at(-1);
    pen.font = pen.font.replace(/\d+px/, "10px");
    const x = Math.max(8, wide - 12 - pen.measureText(words).width - 2 * SMALL.side - SMALL.sign);
    const { done } = smallStrip(kit, x, 6, [["done", "tick", words], ["cut", "scissors", ""]]);
    arrow(kit, done[0] + done[2] - 7, 33);
    return { done };
  } },
  // The whole banner: the app's sign, its sentence, and the languages with Later at the right end in every language.
  "selected-ask": { size: [368, 56], by: 1, each: true, draw: (kit) => {
    const { tones, wide, high, lang, pen } = kit;
    pen.font = pen.font.replace(/\d+px/, "9px");
    plainBox(kit, [14, 4, wide - 28, high - 9], tones.key, 6);
    plainBox(kit, [23, 9, 13, 13], tones.lit, 3);
    bar(kit, 42, 14, wide - 66);
    let from = wide - 19;
    const boxes = [...LANGUAGES, SELECTED[lang].later].toReversed().map((words) => {
      const long = pen.measureText(words).width + 13;
      from -= long + 5;
      const box = flatCap(kit, [from, 29, long, 18]);
      sayAt(kit, words, box[0] + long / 2, 38.5, "center");
      return box;
    });
    const [later, ...languages] = boxes;
    const left = Math.min(...languages.map(([x]) => x));
    return { lang: [left, 29, Math.max(...languages.map(([x, , w]) => x + w)) - left, 18], later };
  } },
  "selected-settings-line": lineOf("selected-into"),
  // Its keys need a line of their own, so the window is narrow and the row high.
  "selected-settings-keys": { ...rowOf("selected-fewer", -2, toggles, 152), by: 0.667 },
  // Its French name is long.
  "selected-settings-time": { ...rowOf("selected-time", -2, stepper, 82), by: 0.833 },
});
