// The stand-ins of the chapter Snip: the bar at the top of the darkened screen, the small keys under a picture and a video, the
// window one draws in, the question before a picture goes, and the panel.

Object.assign(SIGNS, {
  region: "M5 3a2 2 0 0 0-2 2M19 3a2 2 0 0 1 2 2M21 19a2 2 0 0 1-2 2M5 21a2 2 0 0 1-2-2M9 3h1M9 21h1M14 3h1M14 21h1M3 9v1M21 9v1M3 14v1M21 14v1",
  window: "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-16a2 2 0 0 1-2-2v-12a2 2 0 0 1 2-2zM10 4v4M2 8h20M6 4v4",
  screen: "M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-16a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2zM8 21L16 21M12 17L12 21",
  video: "M16 13l5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5M4 6h10a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-10a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z",
  "film-screen": "M15.033 9.44a.647.647 0 0 1 0 1.12l-4.065 2.352a.645.645 0 0 1-.968-.56V7.648a.645.645 0 0 1 .967-.56zM12 17v4M8 21h8M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-16a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2z",
  edit: "M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z",
  record: "M11 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0",
  sound: "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM16 9a5 5 0 0 1 0 6M19.364 18.364a9 9 0 0 0 0-12.728",
  box: "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-14a2 2 0 0 1 2-2z",
  crop: "M6 2v14a2 2 0 0 0 2 2h14M18 22V8a2 2 0 0 0-2-2H2",
  pen: "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497zM15 5l4 4",
  marker: "M9 11l-6 6v3h9l3-3M22 12l-4.6 4.6a2 2 0 0 1-2.8 0l-5.2-5.2a2 2 0 0 1 0-2.8L14 4",
  round: "M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0",
  "line-up": "M13 5H19V11M19 5L5 19",
  line: "M22 2 2 22",
  type: "M12 4v16M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2M9 20h6",
  cover: "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49M14.084 14.158a3 3 0 0 1-4.242-4.242M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143M2 2l20 20",
  numbers: "M11 5h10M11 12h10M11 19h10M4 4h1v5M4 9h2M6.5 20H3.4c0-1 2.6-1.925 2.6-3.5a1.5 1.5 0 0 0-2.6-1.02",
});

// The words of the app that the pages from `page` on say, by the order in which they stand there.
const appWords = (lang, page, what = ":is(b, strong):not(.step, .spot), .way") => [...document.querySelectorAll(`#${lang}-${page} :is(${what})`)].map((one) => one.textContent);
const RED = "#e81123";
const [CAP_HIGH, BAR_EDGE] = [34, 3];

// The paper from edge to edge, and over it `shade`, or nothing. The screen stands still under a dark one.
function wholeGround({ pen, tones, wide, high }, shade = "transparent") {
  for (const fill of [tones.paper, shade]) {
    pen.fillStyle = fill;
    pen.fillRect(0, 0, wide, high);
  }
}
const darkScreen = (kit) => wholeGround(kit, "#0000006b");

// A small key with a sign and a word, as wide as these need, whose left end is at x. What is chosen has a ring, and what
// records a red light. Gives its box.
function wordedKey(kit, x, y, { word = "", sign, on = false, light = false, main = false }) {
  const { pen, tones } = kit;
  const w = word ? pen.measureText(word).width + 44 : 34;
  const box = [x, y, w, CAP_HIGH];
  plainBox(kit, box, main ? tones.on : tones.key, 4);
  const ink = main ? tones.onInk : tones.ink;
  signAt(kit, sign, x + (word ? 19 : w / 2), y + CAP_HIGH / 2, 16, ink);
  if (word) sayAt(kit, word, x + 33, y + CAP_HIGH / 2 + 1, "left", ink);
  if (light) dot(kit, x + w - 6, y + 6, 2, RED);
  if (on) {
    boxPath(pen, x + 1, y + 1, w - 2, CAP_HIGH - 2, 4);
    Object.assign(pen, { strokeStyle: tones.on, lineWidth: 2 });
    pen.stroke();
  }
  return box;
}
const wideOf = ({ pen }, keys) => keys.reduce((sum, { word }) => sum + (word === undefined ? 34 : pen.measureText(word).width + 44), 0);

// Small keys side by side on their plate from x, y on, after `before` units of something else. Gives their boxes.
function strip(kit, x, y, keys, before = 0) {
  plainBox(kit, [x, y, wideOf(kit, keys) + 2 * BAR_EDGE + before, CAP_HIGH + 2 * BAR_EDGE], kit.tones.soft, 7);
  let at = x + BAR_EDGE + before;
  return keys.map((key) => {
    const box = wordedKey(kit, at, y + BAR_EDGE, key);
    at += box[2];
    return box;
  });
}
const middled = (kit, y, keys, before = 0) => strip(kit, (kit.wide - wideOf(kit, keys) - 2 * BAR_EDGE - before) / 2, y, keys, before);

const underPicture = (lang) => {
  const [, copy] = appWords(lang, "snip-part");
  const [close] = appWords(lang, "snip-close", "[data-told] :is(b, strong):not(.step)");
  return [{ word: copy, sign: "copy" }, { word: appWords(lang, "snip-draw")[0], sign: "edit" }, { word: appWords(lang, "snip-save")[0], sign: "save" }, { word: close, sign: "close-tab" }];
};
// The boxes of such keys from x on, each as wide as its word needs.
const keysFrom = (kit, x, y, words, gap = 6) => words.map((word) => {
  const box = [x, y, wideOf(kit, [{ word }]), CAP_HIGH];
  x += box[2] + gap;
  return box;
});
const grown = ([x, y, w, h], by) => [x - by, y - by, w + 2 * by, h + 2 * by];
const named = (boxes, ...names) => Object.fromEntries(names.map((name, n) => [name, boxes[n]]));

// The two halves of the bar, each cut in the gap between them.
const BAR_BY = 0.95;
const halfBar = (draw) => ({ size: [368, 64], by: BAR_BY, each: true, draw: (kit) => {
  darkScreen(kit);
  return draw(kit, appWords(kit.lang, "snip-how"), 12);
} });

// Four tools of the window one draws in, side by side.
const toolsPicture = (signs, ...marks) => ({ size: [200, 56], by: 1.25, draw: (kit) => {
  const { pen, tones, wide, high } = kit;
  pen.fillStyle = tones.key;
  pen.fillRect(0, 0, wide, high);
  const boxes = signs.map((sign, n) => {
    const box = [6 + n * 38, 5, 32, 32];
    signAt(kit, sign, box[0] + 16, box[1] + 16, 16, tones.ink);
    // The sign alone is marked, so that a number stands close to it.
    return grown(box, -6);
  });
  return named(boxes, ...marks);
} });

// A sheet with lines, as the picture one draws on.
function sheetOf(kit, [x, y, w, h], from = 0) {
  plainBox(kit, [x, y, w, h], kit.tones.paper, 1);
  for (let at = y + 16 + from; at < y + h - 8; at += 14) bar(kit, x + 16, at, (w - 32) * (at % 3 === 0 ? 0.7 : 0.9));
}

// A red arrow and two numbers, as one draws them on the picture.
function drawnMarks(kit, x, y) {
  const { pen } = kit;
  Object.assign(pen, { strokeStyle: RED, lineWidth: 6 });
  pen.beginPath();
  for (const [n, [px, py]] of [[260, 330], [400, 220], [364, 226], [400, 220], [396, 256]].entries()) pen[n > 0 ? "lineTo" : "moveTo"](x + px, y + py);
  pen.stroke();
  for (const [n, px] of [440, 520].entries()) {
    dot(kit, x + px, y + 216, 16, RED);
    sayAt(kit, String(n + 1), x + px, y + 217, "center", "#fff");
  }
}

Object.assign(PICTURES, {
  "snip-key": { size: [176, 104], by: 1.692, draw: (kit) => {
    ground(kit);
    const at = (col, row) => keyAt([-18.3, -76], col, row);
    scrollPad(kit, 20, -3, 39);
    flatCap(kit, at(2, 2), "clip");
    flatCap(kit, at(0, 4), "fill");
    flatCap(kit, at(1, 4), "settings");
    flatCap(kit, at(2, 4), "power");
    const snip = flatCap(kit, at(2, 3), "snip");
    arrow(kit, snip[0] + 24, snip[1] + 18);
    return { snip };
  } },
  "snip-bar-pictures": halfBar((kit, [, region, window, full], y) => {
    const keys = [{ word: region, sign: "region", on: true }, { word: window, sign: "window" }, { word: full, sign: "screen" }];
    return named(strip(kit, kit.wide - wideOf(kit, keys) - BAR_EDGE, y, keys), "region", "window", "full");
  }),
  "snip-bar-videos": halfBar((kit, words, y) => {
    const [part, all] = appWords(kit.lang, "snip-video").slice(1);
    const keys = [{ word: part, sign: "video", light: true }, { word: all, sign: "film-screen", light: true }, { sign: "settings" }, { sign: "close-tab" }];
    return named(strip(kit, -BAR_EDGE, y, keys), "region", "full", "settings", "close");
  }),
  "snip-bar-end": { size: [176, 74], by: 1.5, draw: (kit) => {
    darkScreen(kit);
    return named(strip(kit, 28, 8, [{ sign: "settings" }, { sign: "close-tab" }]), "settings", "close");
  } },
  "snip-frame": { size: [368, 124], by: 0.92, each: true, draw: (kit) => {
    const { pen, tones, lang } = kit;
    darkScreen(kit);
    const part = [50, 15, 300, 40];
    sheetOf(kit, part);
    pen.setLineDash([4, 3]);
    boxPath(pen, ...part, 0);
    Object.assign(pen, { strokeStyle: tones.on, lineWidth: 1.5 });
    pen.stroke();
    pen.setLineDash([]);
    const [x, y, w, h] = part;
    const squares = [[0, 0], [0.5, 0], [1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1], [0, 0.5]].map(([a, b]) => [x + a * w - 5, y + b * h - 5, 10, 10]);
    for (const box of squares) plainBox(kit, box, tones.on, 1);
    const [copy] = middled(kit, y + h + 10, underPicture(lang));
    return { from: grown(squares[0], 4), to: grown(squares[4], 4), copy };
  } },
  "snip-strip": { size: [368, 64], by: BAR_BY, each: true, draw: (kit) => {
    darkScreen(kit);
    return named(middled(kit, 12, underPicture(kit.lang)), "copy", "edit", "save", "close");
  } },
  "snip-editor": { size: [368, 176], by: 0.472, each: true, draw: (kit) => {
    const { pen, tones, lang } = kit;
    wholeGround(kit);
    const [x, y, w, h] = [20, 10, 740, 420];
    plainBox(kit, [x, y, w, h], tones.key, 8);
    pen.fillStyle = tones.soft;
    pen.fillRect(x + 1, y + 120, w - 2, h - 121);
    signAt(kit, "snip", x + 58, y + 18, 16, tones.ink);
    bar(kit, x + 74, y + 18, 80);
    signAt(kit, "close-tab", x + w - 24, y + 18, 16, tones.ink);
    signAt(kit, "box", x + w - 56, y + 18, 14, tones.ink);
    const row = y + 42;
    const signs = ["crop", "pen", "marker", "box", "round", "line-up", "line", "type", "cover", "numbers", "delete-all", "undo", "redo"];
    signs.forEach((sign, n) => signAt(kit, sign, x + 24 + n * 38 + (n > 10 ? 13 : 0), row + 16, 16, tones.ink));
    const [copy, save] = underPicture(lang).filter((_, n) => n !== 1);
    const keys = [copy, { ...save, main: true }];
    let at = x + w - 8 - wideOf(kit, keys) - 6;
    const [keeps] = keys.map((key) => {
      const box = wordedKey(kit, at, row - 1, key);
      at += box[2] + 6;
      return box;
    });
    for (const [n, ink] of [RED, "#f7b500", "#107c10", "#0067c0", "#1b1b1b", "#fff"].entries()) dot(kit, x + 190 + n * 28, y + 100, 11, ink);
    signAt(kit, "line-up", x + 24, y + 100, 16, tones.ink);
    bar(kit, x + 40, y + 100, 100);
    bar(kit, x + 410, y + 100, 60);
    const sheetBox = [x + 120, y + 132, 500, 280];
    sheetOf(kit, sheetBox);
    drawnMarks(kit, x, y);
    return { tools: [x + 8, row, 414, 32], inks: [x + 8, y + 84, 345, 32], drawn: [x + 250, y + 214, 156, 122], keeps };
  } },
  "snip-tools-1": toolsPicture(["crop", "pen", "marker", "box"]),
  "snip-tools-2": toolsPicture(["round", "line-up", "line", "type"]),
  "snip-tools-3": toolsPicture(["cover", "numbers", "delete-all", "undo"], "cover"),
  // A line of a made-up letter, whose name is covered.
  "snip-cover": { size: [368, 64], by: 1.5, each: true, draw: (kit) => {
    const { wide, high, tones, pen, rtl, lang } = kit;
    plainBox(kit, [6, 5, wide - 12, high - 10], tones.key, 2);
    const [before, after] = { en: ["Lunch with", "on Friday."], fr: ["Repas avec", "vendredi."], ar: ["غداء مع", "يوم الجمعة."] }[lang];
    const w = pen.measureText(before).width;
    const put = (from, broad) => (rtl ? wide - from - broad : from);
    sayAt(kit, before, rtl ? wide - 28 : 28, high / 2, rtl ? "right" : "left");
    const cover = [put(28 + w + 8, 74), high / 2 - 10, 74, 20];
    pen.fillStyle = RED;
    pen.fillRect(...cover);
    const next = 28 + w + 90;
    sayAt(kit, after, rtl ? wide - next : next, high / 2, rtl ? "right" : "left");
    return { cover };
  } },
  "snip-ask": grey([368, 116], CLOSE_BY, (kit) => {
    const [, , drop, back] = appWords(kit.lang, "snip-close");
    return named(keysFrom(kit, 17, 66, [underPicture(kit.lang)[2].word, drop, back]), "save", "drop", "back");
  }),
  "snip-record": { size: [368, 55], by: 0.85, each: true, draw: (kit) => {
    darkScreen(kit);
    const [mic, sound, record] = appWords(kit.lang, "snip-video").slice(-3);
    const keys = [{ word: record, sign: "record", main: true }, { word: mic, sign: "mic" }, { word: sound, sign: "sound" }, underPicture(kit.lang)[3]];
    return named(middled(kit, 13, keys), "record", "mic", "sound", "close");
  } },
  "snip-recording": { size: [368, 136], by: 0.92, each: true, draw: (kit) => {
    const { pen, tones, wide, lang } = kit;
    wholeGround(kit);
    const [stop] = appWords(lang, "snip-video-2");
    const part = [40, 62, wide - 80, 72];
    sheetOf(kit, part);
    boxPath(pen, ...part.map((v, n) => v + (n < 2 ? -1 : 2)), 0);
    Object.assign(pen, { strokeStyle: RED, lineWidth: 2 });
    pen.stroke();
    const long = pen.measureText(stop).width + 214;
    const [x, y] = [(wide - long) / 2, 12];
    plainBox(kit, [x, y, long, 40], tones.key, 20);
    dot(kit, x + 17, y + 20, 5, RED);
    sayAt(kit, "0:12", x + 30, y + 21);
    signAt(kit, "mic", x + 82, y + 20, 16, tones.ink);
    signAt(kit, "sound", x + 116, y + 20, 16, tones.ink);
    const box = [x + 136, y + 4, long - 174, 32];
    plainBox(kit, box, RED, 16);
    signAt(kit, "box", box[0] + 16, y + 20, 14, "#fff");
    sayAt(kit, stop, box[0] + 28, y + 21, "left", "#fff");
    signAt(kit, "close-tab", x + long - 20, y + 20, 16, tones.ink);
    return { stop: box };
  } },
  // The plate from its left end on, whose length stands before the keys.
  "snip-done": grey([368, 48], CLOSE_BY, (kit) => {
    const [, play, speed, save, copy] = appWords(kit.lang, "snip-play");
    return named(keysFrom(kit, 85, 17, [play, `${speed} 1×`, copy, save], 0), "play", "speed", "copy", "save");
  }),
  // The panel is 500 units wide. In Arabic a row's name stands beside its keys.
  "snip-panel": grey([368, 136], CLOSE_BY, (kit) => {
    const [, open, change, shown] = appWords(kit.lang, "snip-panel");
    const lastOf = (y, words) => keysFrom(kit, 492 + 6 - words.reduce((sum, word) => sum + wideOf(kit, [{ word }]) + 6, 0), y, words);
    return { shown: lastOf(50, [shown])[0], ...named(lastOf(104, [change, open]), "change", "open") };
  }, (room, rtl) => partsSeen(room, 500, 0, rtl ? 0 : 186)),
});
