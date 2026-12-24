// The stand-ins of the chapter Look: the Settings window, its cards and rows, the three looks by day and at night, and the
// keyboard's corner.

const LOOKS = ["native", "et66", "dolch"];
// All that the page `page` names in its steps or under its pictures, the app's names and those that are only bold.
const boldIn = (lang, page) => [...document.querySelectorAll(`#${lang}-${page} .part :is(li, p) > :is(b:not(.step), strong, a, .way)`)].map((one) => one.textContent);

// The same pen with the colours of the look `name`, in its light or dark dress.
function dressed(kit, name, dark) {
  const { look } = Book;
  const { plate, key, legend, enter, enterInk } = look[name][dark ? "dark" : "light"];
  const ground = plate ?? (dark ? look.dolch.dark.plate : `${legend}20`);
  return { ...kit, tones: { ...kit.tones, key, ink: legend, on: enter, onInk: enterInk, lit: enter, litInk: enterInk, lamp: null, soft: ground, line: `${legend}50` } };
}
const lookOf = (name, dark) => ({ size: [368, 117], by: 1, each: true, draw: (kit) => marksOf(boardIn(dressed(kit, name, dark)), "main") });

// Rows under each other: each with its name and what its control draws at its end, whose marks bear the row's name.
const settingRows = (page, rows) => ({ size: [368, 65 * rows.length], by: 0.833, each: true, draw: (kit) => {
  const { wide, tones, rtl, lang } = kit;
  ground(kit);
  const names = boldIn(lang, page);
  return Object.fromEntries(rows.map(([mark, at, control], n) => {
    const top = 3 + n * 78;
    plainBox(kit, [1, top, wide - 2, 72], tones.key);
    const { marks, from } = control(kit, wide - 13, top + 36);
    sayAt(kit, names.at(at), rtl ? from - 14 : 17, top + 27, rtl ? "right" : "left");
    bar(kit, rtl ? from - 134 : 17, top + 47, 120);
    return [mark, Object.values(marks).at(-1)];
  }));
} });

// A row's one button, whose words nobody needs here.
function button(kit, end, y) {
  const box = flatCap(kit, [end - 110, y - 21, 110, 42]);
  bar(kit, end - 85, y, 60);
  return { from: end - 110, marks: { button: box } };
}

// The choices light, dark, and the system's own, whose name the lesson says last.
function choices(kit, end, y) {
  const { pen, lang, rtl } = kit;
  const said = namesIn(lang, "look-mode").at(-1);
  const long = pen.measureText(said).width + 22;
  const auto = flatCap(kit, [end - long, y - 21, long, 42]);
  sayAt(kit, said, end - long / 2, y, "center");
  for (const n of [1, 2]) {
    const [x, , w] = flatCap(kit, [end - long - n * 62, y - 21, 58, 42]);
    bar(kit, x + 14, y, w - 28);
  }
  return { from: end - long - 124 - (rtl ? 6 : 0), marks: { auto } };
}

Object.assign(PICTURES, {
  "look-window": { size: [368, 235], by: 0.418, each: true, draw: (kit) => {
    const { wide, high, tones, rtl, lang } = kit;
    ground(kit);
    plainBox(kit, [0, 0, wide, 46], tones.key);
    const close = flatCap(kit, [wide - 44, 7, 32, 32], "close");
    const list = [0, 46, 212, high - 46];
    plainBox(kit, list, tones.soft);
    for (let n = 0; n < 13; n += 1) {
      const line = [10, 56 + n * 37, 192, 34];
      if (n === 0) plainBox(kit, line, tones.key);
      plainBox(kit, [20, line[1] + 9, 16, 16], tones.soft);
      if (n > 0) bar(kit, rtl ? 100 : 48, line[1] + 17, 92);
    }
    sayAt(kit, namesIn(lang, "look-theme")[1], rtl ? 192 : 48, 73, rtl ? "right" : "left");
    const advanced = flatCap(kit, [wide - 124, 56, 112, 34], "settings");
    for (let n = 0; n < 5; n += 1) {
      const y = 100 + n * 78;
      plainBox(kit, [224, y, wide - 236, 72], tones.key);
      bar(kit, rtl ? wide - 146 : 240, y + 26, 120);
      flatCap(kit, [wide - 130, y + 18, 104, 36]);
    }
    return { list, rows: [224, 100, wide - 236, 384], advanced, close };
  } },
  "look-line-look": lineOf("look-theme", { first: true }),
  "look-line-keyboard": lineOf("look-parts", { said: (lang) => boldIn(lang, "look-parts")[1] }),
  "look-cards": { size: [368, 198], by: 0.833, each: true, draw: (kit) => {
    const { pen, wide, tones, lang } = kit;
    ground(kit);
    const marks = LOOKS.map((name, n) => {
      const card = [4 + n * 146, 6, 142, 226];
      plainBox(kit, card, tones.key, 8);
      for (const [row, dark] of [false, true].entries()) {
        pen.save();
        pen.translate(card[0] + 8, 14 + row * 56);
        pen.scale(0.345, 0.42);
        boardIn(dressed(kit, name, dark));
        pen.restore();
      }
      sayAt(kit, boldIn(lang, "look-theme-2")[n], card[0] + 71, 148, "center");
      return [name, card];
    });
    arrow(kit, wide - 40, 132);
    return Object.fromEntries(marks);
  } },
  ...Object.fromEntries(LOOKS.flatMap((name) => [false, true].map((dark) => [`look-${name}-${dark ? "dark" : "light"}`, lookOf(name, dark)]))),
  "look-size-rows": settingRows("look-size-2", [["size", -2, stepper], ["reset", -1, button]]),
  "look-mode-row": rowOf("look-mode", -2, choices),
  "look-sound-rows": settingRows("look-sounds", [["volume", -2, stepper], ["sound", -1, toggle]]),
  "look-parts-row": rowOf("look-parts", -1, toggle, 48),
  "look-narrow": { size: [176, 68], by: 0.57, each: true, draw: (kit) => marksOf(boardIn(kit, { at: [-5, -3], without: true }), "main") },
});
