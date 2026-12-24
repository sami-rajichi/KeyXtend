// The stand-ins of the chapter Clipboard history: its key, its panel and what one cuts from it, its question and its rows
// in Settings.

Object.assign(SIGNS, {
  clipboard: "M8 5H5v16h14V5h-3M8 3h8v4H8zM12 11v4h3",
  scissors: "M4 6a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M4 18a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0M8.500 7.500 20 17M8.500 16.500 20 7",
  search: "M21 21l-4.34-4.34M3 11a8 8 0 1 0 16 0a8 8 0 1 0-16 0",
  cross: "M18 6 6 18M6 6l12 12",
  pin: "M12 17v5M9 11V4h6v7l3 6H6z",
  above: "m18 15-6-6-6 6",
  below: "m6 9 6 6 6-6",
  bin: "M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 11v6M14 11v6",
  picture: "M4 4h16v16H4zM4 16l5-5 5 5 3-3 3 3",
});

// The made-up copies: what each says, the letters one looks for, and the app's words that no step names.
const COPIES = {
  en: { rows: ["Lunch is at noon on Friday.", "Milk, bread, apples, coffee", "Bread for Friday evening", "Dear Anna, thank you."], letters: "fri", all: "All", files: "Files", no: "No" },
  fr: { rows: ["Le repas est vendredi à midi.", "Lait, pain, pommes, café", "Du pain pour vendredi soir", "Chère Anna, merci."], letters: "ven", all: "Tout", files: "Fichiers", no: "Non" },
  ar: { rows: ["الغداء ظهر يوم الجمعة.", "حليب، خبز، قهوة", "خبز لمساء الجمعة", "عزيزتي سلمى، شكرًا."], letters: "الجم", all: "الكل", files: "الملفات", no: "لا" },
};
// How wide the panel is, how far each row lies below the one before here and in Quick-fill, and where the rows end, as arrows
// may stand beside them.
const PANEL = 480;
const ROW = 48;
const COPY_ROW = 56;
const ROWS_END = 428;

// The first name the app gives in the last step but `back` of the lesson `page`.
const lastName = (lang, page, back = 0) => namesIn(lang, page).at(-1 - back);

// A button of a panel with its sign and its word, as wide as they need, from `x` on, or up to it if `end`.
function wordButton(kit, words, x, y, { end = false, on = false, high = 32 } = {}) {
  const { pen, tones } = kit;
  const wide = pen.measureText(words).width + 42;
  const box = [end ? x - wide : x, y, wide, high];
  plainBox(kit, box, on ? tones.lit : tones.soft, 7);
  // Which sign it is nobody needs to see here.
  plainBox(kit, [box[0] + 11, y + high / 2 - 5.5, 11, 11], tones.line, 3);
  sayAt(kit, words, box[0] + 31, y + high / 2 + 1, "left", on ? tones.litInk : tones.ink);
  return box;
}

// One row of the panel at `y`: its tick, its small picture, what it says, and a bar for the time and the size.
// Gives the part of the row that is free beside its words.
function panelRow(kit, y, { says, tick = 0, pinned = false }) {
  const { pen, tones, rtl } = kit;
  const box = [8, y, ROWS_END - 8, COPY_ROW - 2];
  if (tick) plainBox(kit, box, tones.soft, 8);
  const middle = y + box[3] / 2;
  const check = [16, middle - 11, 22, 22];
  plainBox(kit, check, tick ? tones.on : tones.key, 6);
  if (tick) sayAt(kit, String(tick), 27, middle + 1, "center", tones.onInk);
  plainBox(kit, [47, middle - 17, 46, 34], tones.soft, 6);
  if (says) for (let n = 0; n < 3; n += 1) bar(kit, 58, middle - 8 + n * 8, 24);
  else signAt(kit, "picture", 70, middle, 20, tones.ink);
  const [from, to] = [102, ROWS_END - (pinned ? 30 : 8)];
  if (says) sayAt(kit, says, rtl ? to : from, middle - 7, rtl ? "right" : "left");
  bar(kit, rtl ? to - 120 : from, middle + (says ? 10 : 0), 120);
  if (pinned) signAt(kit, "pin", ROWS_END - 15, middle, 13, tones.ink);
  const said = pen.measureText(says ?? "").width + 16;
  return rtl ? [from, y, to - from - said, box[3]] : [from + said, y, ROWS_END - from - said, box[3]];
}

// The buttons under the rows, where `count` rows are chosen.
function panelFoot(kit, y, count) {
  const { pen, tones, lang } = kit;
  pen.fillStyle = tones.line;
  pen.fillRect(0, y, PANEL, 0.7);
  let x = 12;
  const marks = {};
  for (const name of ["preview", "pin", "delete"]) {
    marks[name] = wordButton(kit, namesIn(lang, `copies-${name === "preview" ? "look" : name}`)[1], x, y + 7);
    x += marks[name][2] + 8;
  }
  marks.insert = wordButton(kit, `${lastName(lang, "copies-paste")} (${count})`, PANEL - 12, y + 7, { end: true, on: true });
  return marks;
}

// The line one looks for something in, and the kinds under it.
function panelTop(kit, y, letters) {
  const { pen, tones, lang, rtl } = kit;
  const search = [10, y, PANEL - 20, 34];
  plainBox(kit, search, tones.paper, 7);
  signAt(kit, "search", rtl ? PANEL - 26 : 26, y + 17, 15, tones.ink);
  if (letters) {
    sayAt(kit, letters, rtl ? PANEL - 42 : 42, y + 18, rtl ? "right" : "left");
    const long = pen.measureText(letters).width;
    pen.fillStyle = tones.on;
    pen.fillRect(rtl ? PANEL - 45 - long : 43 + long, y + 9, 1.5, 17);
  } else bar(kit, rtl ? PANEL - 132 : 42, y + 17, 90);
  const images = namesIn(lang, "copies-find").at(-1);
  const { all, files } = COPIES[lang];
  let x = rtl ? PANEL - 10 : 10;
  const chips = [all, null, images, files, null].map((name) => {
    const wide = name ? pen.measureText(name).width + 20 : 52;
    const box = [rtl ? x - wide : x, y + 42, wide, 28];
    plainBox(kit, box, name === all ? tones.lit : tones.soft, 14);
    if (name) sayAt(kit, name, box[0] + wide / 2, y + 57, "center", name === all ? tones.litInk : tones.ink);
    else bar(kit, box[0] + 12, y + 56, 28);
    x += (rtl ? -1 : 1) * (wide + 4);
    return box;
  });
  const left = Math.min(...chips.map(([at]) => at));
  return { search, chips: [left, y + 42, Math.max(...chips.map(([at, , wide]) => at + wide)) - left, 28] };
}

// A picture of the panel, `high` on the page. `parts` gives the one part it shows of it, by the picture's room and the side
// a language begins at: the whole panel is seen from further away.
const cut = (high, draw, parts = null) => ({ size: [368, high], by: parts ? CLOSE_BY : 368 / PANEL, each: true, draw: (kit) =>
  partly(kit, parts ? parts(kit.wide, kit.rtl) : [[0, PANEL]], (part) => {
    plainBox(part, [-10, -10, PANEL + 20, kit.high + 20], kit.tones.key);
    return draw(part, COPIES[kit.lang]);
  }) });

Object.assign(PICTURES, {
  "copies-key": { size: [176, 104], by: 1.692, draw: (kit) => {
    const { pen, tones, high } = kit;
    pen.fillStyle = tones.soft;
    pen.fillRect(0, 0, 84, high);
    scrollPad(kit, 0, 31, 39);
    flatCap(kit, [42, -13.8, 36.3, 27]);
    flatCap(kit, [42, 48.2, 36.3, 27], "scissors");
    const clip = flatCap(kit, [42, 17.2, 36.3, 27], "clipboard");
    arrow(kit, 68, 34);
    return { clip };
  } },
  "copies-panel": cut(384, (kit, { rows }) => {
    const { pen, tones, lang, rtl } = kit;
    const title = document.querySelector(`#${lang}-copies-name`).textContent;
    signAt(kit, "clipboard", 20, 30, 15, tones.ink);
    sayAt(kit, title, 36, 24);
    bar(kit, 36, 39, 90);
    wordButton(kit, namesIn(lang, "copies-delete-2")[0], PANEL - 44, 14, { end: true });
    signAt(kit, "cross", PANEL - 22, 30, 14, tones.ink);
    pen.direction = rtl ? "rtl" : "ltr";
    const top = panelTop(kit, 60);
    const says = [rows[1], rows[0], null, rows[2], rows[3]];
    const boxes = says.map((words, n) => panelRow(kit, 144 + n * COPY_ROW, { says: words, pinned: n === 0, tick: n === 1 ? 1 : 0 }));
    for (const [sign, y] of [["above", 225], ["below", 297]]) flatCap(kit, [434, y, 38, 46], sign);
    bar(kit, 443, 284, 20);
    return { ...top, row: boxes[1], ...panelFoot(kit, 451, 1) };
  }),
  "copies-tick": cut(144, (kit, { rows }) => {
    const row = panelRow(kit, 13, { says: rows[0], tick: 1 });
    return { row, ...panelFoot(kit, 134, 1) };
  }),
  "copies-rows": cut(192, (kit, { rows }) => {
    const boxes = [0, 1, 3].map((n, at) => panelRow(kit, 14 + at * COPY_ROW, { says: rows[n], tick: at + 1 }));
    return { first: boxes[0], insert: panelFoot(kit, 193, 3).insert };
  }),
  "copies-find": cut(180, (kit, { rows, letters }) => {
    const top = panelTop(kit, 8, letters);
    for (const [at, n] of [0, 2].entries()) panelRow(kit, 86 + at * COPY_ROW, { says: rows[n] });
    return top;
  }, (room, rtl) => [rtl ? [PANEL - room, PANEL] : [0, room]]),
  "copies-head": { size: [176, 52], by: 0.9, each: true, draw: (kit) => {
    const { tones, wide, lang } = kit;
    ground(kit);
    plainBox(kit, [-20, 4, wide + 12, 100], tones.key, 8);
    plainBox(kit, [-20, 50, wide + 2, 34], tones.paper, 7);
    const all = wordButton(kit, namesIn(lang, "copies-delete-2")[0], wide - 52, 11, { end: true });
    signAt(kit, "cross", wide - 30, 27, 14, tones.ink);
    arrow(kit, all[0] + all[2] - 9, 29);
    return { all };
  } },
  "copies-ask": cut(112, (kit) => {
    const { lang } = kit;
    signAt(kit, "bin", PANEL / 2, 20, 26, kit.tones.ink);
    bar(kit, PANEL / 2 - 110, 53, 220);
    const yes = namesIn(lang, "copies-delete-2")[1];
    const marks = { no: wordButton(kit, COPIES[lang].no, PANEL / 2 - 4, 72, { end: true }), yes: wordButton(kit, yes, PANEL / 2 + 4, 72) };
    return marks;
  }, (room) => [[(PANEL - room) / 2, (PANEL + room) / 2]]),
  "copies-settings-line": lineOf("copies-days"),
  // Its hint is long, so the window is narrow and the row high.
  "copies-settings-days": { ...rowOf("copies-days", -1, stepper, 152), by: 0.766 },
});
