// The stand-ins that show the keyboard, whole or a part of it from near. All are cut from one drawing, in units of the
// page where the whole keyboard is as wide as the column.

Object.assign(SIGNS, {
  moon: "M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5",
  lensLess: "M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0M16 16l5 5M8 11h6",
  lensMore: "M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0M16 16l5 5M8 11h6M11 8v6",
  close: "M18 6 6 18M6 6l12 12",
  grip: "M6 9h.01M12 9h.01M18 9h.01M6 15h.01M12 15h.01M18 15h.01",
  menu: "M4 4h16v16H4zM8 9h8M8 12h8M8 15h8",
  corner: "M9 5H5v4M5 5l14 14M19 15v4h-4",
  mic: "M9 5a3 3 0 0 1 6 0v6a3 3 0 0 1-6 0zM5 11a7 7 0 0 0 14 0M12 18v3",
  clip: "M8 5H5v16h14V5h-3M8 3h8v4H8zM12 11v4h3",
  snip: "M4 6a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M4 18a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M8.500 7.500 20 17M8.500 16.500 20 7",
  shortcuts: "M9 9V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z",
  bksp: "M9 6h12v12H9l-6-6zM12 10l5 4M17 10l-5 4",
  tab: "M3 12h13M11 7l5 5-5 5M20 6v12",
  enter: "M20 5v8H5M10 8l-5 5 5 5",
  up: "m6 15 6-6 6 6",
  down: "m6 9 6 6 6-6",
  win: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
});

// The letters on the keys of each language's keyboard, row by row, what its other keys say, and its name.
const LETTERS = {
  en: { rows: ["`1234567890-=", "qwertyuiop[]\\", "asdfghjkl;'", "\\zxcvbnm,./"], words: ["Esc", "Del", "Caps"], sizes: "SML", tongue: ["ع EN FR", "English · US"] },
  fr: { rows: ["²&é\"'(-è_çà)=", "azertyuiop^$*", "qsdfghjklmù", "<wxcvbn,;:!"], words: ["Échap", "Suppr", "Verr."], sizes: "PMG", tongue: ["EN FR ع", "Français · France"] },
  ar: { rows: ["ذ1234567890-=", "ضصثقفغعهخحجد\\", "شسيبلاتنمكط", "\\ئءؤرىةوزظ/"], words: ["Esc", "Del", "Caps"], sizes: "صمك", tongue: ["FR ع EN", "العربية"] },
};
const ROW_TOPS = [22.5, 39.5, 55.5, 72, 89];
const HIGH = 14;

// Each key's place by its name, beside the letters': left edge, row, width, and its sign.
const CAPS = {
  esc: [8.5, 0, 14.5], bksp: [254, 0, 32.5, "bksp"], tab: [8.5, 1, 24, "tab"], del: [262.5, 1, 24], caps: [8.5, 2, 28], enter: [231.5, 2, 55, "enter"],
  shift: [8.5, 3, 19.5, "shift"], rshift: [223, 3, 28, "shift"], up: [253.5, 3, 15, "up"], menu: [271, 3, 15.5, "menu"],
  ctrl: [8.5, 4, 19.5], win: [30.5, 4, 15, "win"], alt: [48, 4, 15], lang: [65.5, 4, 28], space: [96, 4, 120.5], altgr: [218.5, 4, 15],
  left: [236, 4, 15, "back"], down: [253.5, 4, 15, "down"], right: [271, 4, 15.5, "next"],
  rclick: [293, 0, 19, "rclick"], grab: [314, 0, 19, "grab"], shortcuts: [335.5, 0, 19, "shortcuts"], mic: [335.5, 1, 19, "mic"], clip: [335.5, 2, 19, "clip"],
  snip: [335.5, 3, 19, "snip"], fill: [293, 4, 19, "fill"], settings: [314, 4, 19, "settings"], power: [335.5, 4, 19, "power"],
};
const SIDE = Object.keys(CAPS).indexOf("rclick");
const BAR = { grip: 14, words: 230.5, mode: 245, smaller: 260, s: 275, m: 289.5, l: 304.5, bigger: 319.5, minimise: 334.5, close: 349.5 };
const BAR_SIGNS = { grip: "grip", words: "menu", mode: "moon", smaller: "lensLess", bigger: "lensMore", minimise: "less", close: "close" };

// Words on a key, which a picture may cut as it cuts the key.
function wordOn({ pen }, words, x, y, high, ink) {
  const { font } = pen;
  pen.font = font.replace(/[\d.]+px/, `${high}px`);
  Object.assign(pen, { fillStyle: ink, textAlign: "center", textBaseline: "middle" });
  pen.fillText(words, x, y + 0.4);
  pen.font = font;
}

function keyCaps(kit, { lit, letters, without }) {
  const { tones } = kit;
  const marks = {};
  const { rows, words, tongue } = letters;
  const said = { esc: words[0], del: words[1], caps: words[2], ctrl: "Ctrl", alt: "Alt", altgr: "AltGr", space: tongue[1] };
  rows.forEach((row, n) => [...row].forEach((letter, at) => {
    const x = [26, 35, 39.5, 30.5][n] + at * 17.5;
    const box = flatCap(kit, [x, ROW_TOPS[n], 15, HIGH]);
    wordOn(kit, letter, x + 7.5, ROW_TOPS[n] + HIGH / 2, 6.5, tones.ink);
    // The key of C, whatever the language.
    if (n === 3 && at === 3) marks.c = box;
  }));
  Object.entries(CAPS).forEach(([name, [x, row, wide, sign]], n) => {
    if (without && n >= SIDE) return;
    const on = name === lit || (name === "enter" && !lit);
    marks[name] = flatCap(kit, [x, ROW_TOPS[row], wide, HIGH], sign, on);
    if (said[name]) wordOn(kit, said[name], x + wide / 2, ROW_TOPS[row] + HIGH / 2, 5, on ? tones.litInk : tones.ink);
  });
  // The language key shows the language before, the one in use, and the next.
  const [x, row] = CAPS.lang;
  tongue[0].split(" ").forEach((one, n) => {
    const box = [x + n * 9.3, ROW_TOPS[row], 9.3, HIGH];
    wordOn(kit, one, box[0] + 4.7, ROW_TOPS[row] + HIGH / 2, n === 1 ? 6 : 4.2, tones.ink);
    if (n !== 1) marks[n === 0 ? "langBack" : "langNext"] = box;
  });
  return marks;
}

// The bar on top, whose buttons move to the left with the keyboard's right edge.
function topBar(kit, letters, shift) {
  const { tones } = kit;
  const marks = {};
  for (const [name, x] of Object.entries(BAR)) {
    const at = name === "grip" ? x : x - shift;
    marks[name] = [at - 7, 6.5, 14, 14];
    if (BAR_SIGNS[name]) signAt(kit, BAR_SIGNS[name], at, 13.5, 8.5, tones.ink);
    else wordOn(kit, letters.sizes["sml".indexOf(name)], at, 13.5, 6.5, tones.ink);
  }
  return marks;
}

// The keyboard from its point `at` on, with the key `lit` lit, or `without` its side block. Gives every key's mark, the
// bar's, and those of its four parts.
function boardIn(kit, { at: [left, top] = [0, 0], lit = null, without = false, letters = LETTERS[kit.lang] ?? LETTERS.en } = {}) {
  const { pen, tones } = kit;
  const shift = without ? 65 : 0;
  pen.save();
  pen.translate(-left, -top);
  plainBox(kit, [3.5, 3.5, 356 - shift, 104], tones.soft, 6);
  const marks = { ...topBar(kit, letters, shift), ...keyCaps(kit, { lit, letters, without }) };
  marks.bar = [8.5, 6.5, 346 - shift, 14];
  marks.main = [8.5, ROW_TOPS[0], 278, 80.5];
  if (!without) {
    scrollPad(kit, 313, 62.5, 20.5);
    for (const [name, dx, dy] of [["up", 0, -13], ["down", 0, 13], ["back", -13, 0], ["next", 13, 0]]) signAt(kit, name, 313 + dx, 62.5 + dy, 7, tones.ink);
    Object.assign(marks, { side: [293, ROW_TOPS[0], 61.5, 80.5], pad: [292.5, 42, 41, 41] });
  }
  marks.corner = [354 - shift, 102, 10, 10];
  plainBox(kit, marks.corner, tones.key, 5);
  signAt(kit, "corner", 359 - shift, 107, 6, tones.ink);
  pen.restore();
  return Object.fromEntries(Object.entries(marks).map(([name, [x, y, w, h]]) => [name, [x - left, y - top, w, h]]));
}

// Only the marks `names`, as those of a picture must lie inside it.
const marksOf = (marks, ...names) => Object.fromEntries(names.map((name) => [name, marks[name]]));

// The box around all `boxes`.
function around(...boxes) {
  const [x, y] = [0, 1].map((n) => Math.min(...boxes.map((box) => box[n])));
  return [x, y, Math.max(...boxes.map((box) => box[0] + box[2])) - x, Math.max(...boxes.map((box) => box[1] + box[3])) - y];
}

// A part of the keyboard from near, as large as a step's picture, from `at` on: with the pointer on the thing `on`, as far
// from its middle as `off` says, and the marks `names`.
const partOf = (at, on, names, { lit = null, off = [2, 1], each = true } = {}) => ({ size: [176, 104], by: 3.19, each, draw: (kit) => {
  const marks = boardIn(kit, { at, lit });
  const [x, y, w, h] = marks[on];
  pointAt(kit, x + w / 2 + off[0], y + h / 2 + off[1]);
  return marksOf(marks, ...names);
} });

// The arrow as large beside the near keys as it is on a screen.
function pointAt(kit, x, y) {
  const { pen } = kit;
  pen.save();
  pen.translate(x, y);
  pen.scale(0.53, 0.53);
  arrow(kit, 0, 0);
  pen.restore();
}
