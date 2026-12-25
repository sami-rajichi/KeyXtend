// The stand-ins of the chapter Quick-fill: its key, the pages of its panel or what one cuts from them, and two parts of
// Settings.

Object.assign(SIGNS, {
  folder: "M3 5h6l2 3h10v11H3z",
  person: "M8 7a4 4 0 1 0 8 0a4 4 0 1 0-8 0M4 21v-2a4 4 0 0 1 4-4h8a4 4 0 0 1 4 4v2",
  login: "M2 16a5 5 0 1 0 10 0a5 5 0 1 0-10 0M10.500 12.500 20 3M16 7l3 3",
  stick: "M9 2h6v6H9zM7 8h10v11a3 3 0 0 1-3 3h-4a3 3 0 0 1-3-3z",
});

// What the made-up entries are called, a made-up password for the backup, and the names of made-up places.
const FILLS = {
  en: { entries: ["Flower shop", "Home"], typed: "seven green boats", folder: "Papers" },
  fr: { entries: ["Fleuriste", "Maison"], typed: "sept bateaux verts", folder: "Papiers" },
  ar: { entries: ["متجر الزهور", "منزلي"], typed: "سبعة قوارب خضراء", folder: "أوراق" },
};
const FILL_USER = "ali@example.com";
const FILL_STICK = "BACKUP (E:)";
// How wide the panel is and the ground that a crop shows beside it, the panel's side, and how high a button is.
const FILL = { wide: 600, ground: 40, side: 8, button: 32 };

// The names that the note `n` of a lesson gives after its own.
const notedIn = (lang, page, n) => [...document.querySelectorAll(`#${lang}-${page} .notes p:nth-of-type(${n}) :is(b, .way)`)].slice(1).map((one) => one.textContent);

// The first name that is taught in the steps of a lesson itself: names that lead elsewhere do not move it.
const ownIn = (lang, page) => document.querySelector(`#${lang}-${page} .steps li b:not(.step)`).textContent;

// The place of a number clear under a button, or on the ground beside the panel at the height of a thing, as the number's
// middle lies on the upper edge of its mark: at the panel's end, or where its lines begin.
const underButton = ([x, y, w, h]) => [x, y + h + 14, w, 4];
const besideButton = ([, y, , h]) => [FILL.wide + 10, y + h / 2, 20, 4];
const beforeLine = ([, y, , h]) => [-26, y + h / 2, 20, 4];
// The empty end of a line one types in.
const endOfLine = ([x, y, w, h]) => [x + w - 40, y + h / 2 - 2, 20, 4];

// Buttons in a row at `y`, from `x` on or up to it: each with its word, or a bar where nobody needs it.
function fillButtons(kit, names, x, y, { end = false, on = -1 } = {}) {
  const boxes = [];
  let at = x;
  for (const [n, name] of (end ? [...names.entries()].toReversed() : names.entries())) {
    let box = [end ? at - 64 : at, y, 64, FILL.button];
    if (name) box = wordButton(kit, name, at, y, { end, on: n === on, high: FILL.button });
    else {
      plainBox(kit, box, kit.tones.soft, 7);
      bar(kit, box[0] + 14, y + FILL.button / 2, 36);
    }
    at = end ? box[0] - 8 : box[0] + box[2] + 8;
    boxes[n] = box;
  }
  return boxes;
}

// A line one types in, with `words` after a bar for its name if `named`. Gives its box.
function fillLine(kit, y, words, { to = FILL.wide - FILL.side, named = false } = {}) {
  const { tones, rtl } = kit;
  plainBox(kit, [FILL.side, y, to - FILL.side, 34], tones.paper, 7);
  const inside = named ? 96 : 16;
  // An address reads from the left in every language, as in the app.
  const turned = rtl && words !== FILL_USER;
  if (named) bar(kit, rtl ? to - 76 : FILL.side + 14, y + 17, 60);
  if (words) sayAt(kit, words, turned ? to - inside : FILL.side + (rtl ? 16 : inside), y + 18, turned ? "right" : "left");
  return [FILL.side, y, to - FILL.side, 34];
}

// One row of the panel: its sign, its name and what stands under it (a bar if nobody reads them), and its buttons at the end.
function fillRow(kit, y, { sign, says, hint = null, buttons }) {
  const { tones, rtl } = kit;
  const boxes = fillButtons(kit, buttons, FILL.wide - 2 * FILL.side, y + 7, { end: true });
  plainBox(kit, [16, y + 6, 34, 34], tones.soft, 6);
  signAt(kit, sign, 33, y + 23, 17, tones.ink);
  const x = rtl ? boxes[0][0] - 12 : 60;
  if (says) sayAt(kit, says, x, y + 15, rtl ? "right" : "left");
  else bar(kit, rtl ? x - 60 : x, y + 15, 60);
  if (hint) sayAt(kit, hint, 60, y + 33, "left", tones.line);
  else if (hint === null) bar(kit, rtl ? x - 110 : x, y + 33, 110);
  return { buttons: boxes, state: [rtl ? x - 190 : x + 220, y + 23, 30, 17] };
}

// The row of the made-up login. Gives its last two buttons.
function fillLogin(kit, y, { says = FILLS[kit.lang].entries[0], hint = FILL_USER } = {}) {
  const { lang } = kit;
  const [user, password] = notedIn(lang, "fill-login", 1);
  const [both, open] = [namesIn(lang, "fill-login")[1], namesIn(lang, "fill-one")[1]];
  const { buttons } = fillRow(kit, y, { sign: "login", says, hint, buttons: [user, password, both, open] });
  return { both: buttons[2], open: buttons[3] };
}

// The kinds in a line, all of them chosen. Gives the line's box.
function fillChips(kit, y) {
  const { tones, rtl } = kit;
  const wides = [46, 66, 62, 58, 60, 60, 74];
  let x = rtl ? FILL.wide - FILL.side : FILL.side;
  for (const [n, wide] of wides.entries()) {
    const at = rtl ? x - wide : x;
    plainBox(kit, [at, y, wide, 28], n ? tones.soft : tones.lit, 14);
    bar(kit, at + 14, y + 14, wide - 28);
    x += (rtl ? -1 : 1) * (wide + 4);
  }
  return [FILL.side, y, FILL.wide - 2 * FILL.side, 28];
}

// A picture of the panel and the ground around it, `high` on the page. `parts` gives those it shows of it by the
// picture's room and the side a language begins at.
const fillCut = (high, draw, parts, by = CLOSE_BY) => ({ size: [368, high], by, each: true, draw: (kit) =>
  partly(kit, parts(kit.wide, kit.rtl), (part) => {
    ground({ ...part, wide: FILL.wide + FILL.ground });
    kit.pen.fillRect(-FILL.ground, 0, FILL.ground, kit.high);
    plainBox(part, [0, -10, FILL.wide, kit.high + 20], kit.tones.key);
    return draw(part, FILLS[kit.lang]);
  }) });

// What a picture shows of the panel: all of it, its right end with the ground beside it or without, or also the
// beginning of its lines, `left` units of them, with the ground before them.
const FILL_SHOWS = {
  whole: () => [[0, FILL.wide]],
  end: (room) => partsSeen(room, FILL.wide, 0, 0),
  beside: (room) => partsSeen(room, FILL.wide + FILL.ground, 0, 0),
  both: (left) => (room) => partsSeen(room, FILL.wide + FILL.ground, 6 - FILL.ground, left),
  // In Arabic the words stand at the right, beside the buttons already.
  named: (left) => (room, rtl) => partsSeen(room, FILL.wide + FILL.ground, 0, rtl ? 0 : left),
};

// The buttons under a page's first line: one at the left, which goes back, and `names` at the right.
const fillBand = (kit, y, names, on = -1) => {
  fillButtons(kit, [null], FILL.side, y);
  return fillButtons(kit, names, FILL.wide - FILL.side, y, { end: true, on });
};

// The upper right corner of the panel with a little ground above it: from the button before the last one or from the last one on.
const fillCorner = (draw) => ({ size: [176, 44], by: CLOSE_BY, each: true, draw: (kit) => {
  const { tones, wide, lang } = kit;
  ground(kit);
  plainBox(kit, [-20, 4, wide + 40, 100], tones.key);
  return draw(kit, { fresh: namesIn(lang, "fill-save")[1], backup: namesIn(lang, "fill-safe")[1] });
} });

Object.assign(PICTURES, {
  "fill-key": { size: [176, 88], by: 1.692, draw: (kit) => {
    ground(kit);
    scrollPad(kit, 78, -37, 39);
    for (const x of [-20, 82.3]) flatCap(kit, [x, 14, x < 0 ? 30 : 36.3, 27]);
    const fill = flatCap(kit, [28, 14, 36.3, 27], "fill");
    arrow(kit, 54, 29);
    return { fill };
  } },
  "fill-list": fillCut(148, (kit) => {
    const { tones, rtl, lang } = kit;
    signAt(kit, "login", 24, 24, 15, tones.ink);
    sayAt(kit, document.querySelector(`#${lang}-fill-name`).textContent, 40, 24);
    signAt(kit, "cross", FILL.wide - 24, 24, 14, tones.ink);
    fillButtons(kit, namesIn(lang, "fill-safe").slice(1, 2), FILL.wide - 46, 8, { end: true });
    fillLine(kit, 46, "");
    signAt(kit, "search", rtl ? FILL.wide - 26 : 26, 63, 15, tones.ink);
    bar(kit, rtl ? FILL.wide - 132 : 42, 63, 90);
    fillChips(kit, 86);
    fillLogin(kit, 120);
    fillRow(kit, 120 + ROW, { sign: "person", says: FILLS[lang].entries[1], buttons: [namesIn(lang, "fill-one")[1]] });
    return {};
  }, FILL_SHOWS.whole, 368 / FILL.wide),
  // The two lines above the rows, from the side they begin at.
  "fill-search": fillCut(60, (kit) => {
    const { tones, rtl } = kit;
    const place = rtl ? besideButton : beforeLine;
    const search = fillLine(kit, 4, "");
    signAt(kit, "search", rtl ? FILL.wide - 26 : 26, 21, 15, tones.ink);
    bar(kit, rtl ? FILL.wide - 132 : 42, 21, 90);
    return { search: place(search), kinds: place(fillChips(kit, 42)) };
  }, (room, rtl) => (rtl ? FILL_SHOWS.beside(room) : [[6 - FILL.ground, room + 6 - FILL.ground]])),
  // What lies at the edge of the two is cut: nobody needs it there.
  "fill-new": fillCorner((kit, { fresh }) => {
    const [made, after] = fillButtons(kit, [fresh, null], 24, 10);
    signAt(kit, "cross", after[0] + after[2] + 18, 26, 14, kit.tones.ink);
    return { new: made };
  }),
  "fill-head": fillCorner((kit, { backup }) => {
    signAt(kit, "cross", kit.wide - 28, 26, 14, kit.tones.ink);
    const [, saved] = fillButtons(kit, [null, backup], kit.wide - 46, 10, { end: true });
    return { backup: saved };
  }),
  "fill-form": fillCut(104, (kit) => {
    const { lang } = kit;
    const [make, save] = [ownIn(lang, "fill-make"), namesIn(lang, "fill-save-2").at(-1)];
    const [, saved] = fillBand(kit, 4, [null, save], 1);
    const [first] = fillButtons(kit, [null, null], FILL.wide - 2 * FILL.side, 42, { end: true });
    const user = fillLine(kit, 41, FILL_USER, { to: first[0] - 8, named: true });
    const buttons = fillButtons(kit, [null, null, null, make], FILL.wide - 2 * FILL.side, 82, { end: true });
    fillLine(kit, 81, "••••••••", { to: buttons[0][0] - 8, named: true });
    return { lines: endOfLine(user), save: besideButton(saved), make: besideButton(buttons[3]) };
  }, FILL_SHOWS.both(222)),
  // The right end of the row, without its name: that has no room beside the French buttons.
  "fill-row": fillCut(40, (kit) => fillLogin(kit, 1, { says: null, hint: null }), FILL_SHOWS.end),
  "fill-entry": fillCut(112, (kit) => {
    const { lang, rtl } = kit;
    const [edit] = fillBand(kit, 6, [ownIn(lang, "fill-change")]);
    const insert = namesIn(lang, "fill-one")[2];
    const rows = [[FILL_USER, [insert]], ["••••••••", [insert, notedIn(lang, "fill-one", 1)[0]]]].map(([says, names], n) => {
      const y = 40 + n * ROW;
      const buttons = fillButtons(kit, names, FILL.wide - 2 * FILL.side, y + 7, { end: true });
      bar(kit, rtl ? buttons[0][0] - 82 : 20, y + 14, 70);
      sayAt(kit, says, rtl ? buttons[0][0] - 12 : 20, y + 31, rtl ? "right" : "left");
      return buttons[0];
    });
    return { edit: besideButton(edit), insert: besideButton(rows[0]) };
  }, FILL_SHOWS.named(170)),
  "fill-places": fillCut(86, (kit, { folder: name }) => {
    const pick = namesIn(kit.lang, "fill-safe").at(-1);
    fillRow(kit, 4, { sign: "folder", says: name, buttons: [pick] });
    const { buttons: [last] } = fillRow(kit, 4 + ROW, { sign: "stick", says: FILL_STICK, buttons: [pick] });
    return { pick: besideButton(last) };
  }, FILL_SHOWS.named(190)),
  "fill-password": fillCut(71, (kit, { typed }) => {
    const line = fillLine(kit, 6, typed);
    const [done] = fillBand(kit, 46, [namesIn(kit.lang, "fill-safe-2").at(-1)], 0);
    return { line: (kit.rtl ? besideButton : beforeLine)(line), done: besideButton(done) };
  }, (room, rtl) => (rtl ? FILL_SHOWS.beside : FILL_SHOWS.both(190))(room)),
  // The line under a place's name is smaller than the names, and it is what one reads here.
  "fill-backup": fillCut(100, (kit, { folder: name }) => {
    const remove = namesIn(kit.lang, "fill-see").at(-1);
    const { state } = fillRow(kit, 3, { sign: "folder", says: name, buttons: [remove] });
    fillRow(kit, 3 + ROW, { sign: "stick", says: FILL_STICK, buttons: [remove] });
    return { state };
  }, (room, rtl) => [rtl ? [FILL.wide - room, FILL.wide] : [0, room]], 0.953),
  "fill-backup-foot": fillCut(80, (kit) => {
    const { lang } = kit;
    const [change] = fillButtons(kit, [ownIn(lang, "fill-secret"), ownIn(lang, "fill-keepass")], FILL.side, 7);
    return { change: underButton(change) };
  }, (room) => [[0, room]]),
  "fill-keepass": fillCut(40, (kit) => {
    const [, , bring] = fillBand(kit, 8, [null, null, ownIn(kit.lang, "fill-keepass")]);
    return { bring: besideButton(bring) };
  }, FILL_SHOWS.beside),
  "fill-settings-line": lineOf("fill-way"),
  "fill-settings-backup": rowOf("fill-way", -1, (kit, end, y) => {
    const open = flatCap(kit, [end - 42, y - 21, 42, 42], "next");
    return { from: end - 42, marks: { open } };
  }),
});
