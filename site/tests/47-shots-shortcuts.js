// The stand-ins of the chapter Shortcuts and Power: the side block with its pages of shortcuts, the Power key, and the page
// of Settings that sets their order.

// The shortcuts' signs, by the app's names for them.
Object.assign(SIGNS, {
  copy: "M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-10a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2zM4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2",
  paste: "M11 14h10M16 4h2a2 2 0 0 1 2 2v1.344M17 18l4-4-4-4M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 1.793-1.113M9 2h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-6a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1z",
  cut: "M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0M8.12 8.12 12 12M20 4 8.12 15.88M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0M14.8 14.8 20 20",
  "select-all": "M14 21h1M14 3h1M19 3a2 2 0 0 1 2 2M21 14v1M21 19a2 2 0 0 1-2 2M21 9v1M3 14v1M3 9v1M5 21a2 2 0 0 1-2-2M5 3a2 2 0 0 0-2 2M7 12h10M7 16h6M7 8h8M9 21h1M9 3h1",
  undo: "M9 14 4 9l5-5M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11",
  redo: "M15 14l5-5-5-5M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13",
  "copy-all": "M9 2h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-6a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1zM8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2M16 4h2a2 2 0 0 1 2 2v4M21 14H11M15 10l-4 4 4 4",
  "cut-all": "M17 17l-2.18-2.18M9.56 14.44 17 7M9.56 9.56 12 12M7 15.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0M7 8.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-14a2 2 0 0 1 2-2z",
  "delete-all": "M21 21H8a2 2 0 0 1-1.42-.587l-3.994-3.999a2 2 0 0 1 0-2.828l10-10a2 2 0 0 1 2.829 0l5.999 6a2 2 0 0 1 0 2.828L12.834 21M5.082 11.09l8.828 8.828",
  find: "M21 21l-4.34-4.34M3 11a8 8 0 1 0 16 0a8 8 0 1 0-16 0",
  save: "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7M7 3v4a1 1 0 0 0 1 1h7",
  print: "M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6M7 14h10a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-10a1 1 0 0 1-1-1v-6a1 1 0 0 1 1-1z",
  emoji: "M15 10V9M16.472 15a6 6 0 01-8.943 0M9 10V9M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0",
  "switch-app": "M8 3 4 7l4 4M4 7h16M16 21l4-4-4-4M20 17H4",
  "show-desktop": "M12 13V7M15 10l-3 3-3-3M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-16a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2zM12 17v4M8 21h8",
  "file-explorer": "M6 14l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
  "lock-pc": "M5 11h14a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM7 11V7a5 5 0 0 1 10 0v4",
  "task-manager": "M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2",
  "close-window": "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-14a2 2 0 0 1 2-2zM15 9l-6 6M9 9l6 6",
  "new-tab": "M5 12h14M12 5v14",
  "close-tab": "M18 6 6 18M6 6l12 12",
  "reopen-tab": "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5M12 7v5l4 2",
  refresh: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8M21 3v5h-5M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16M8 16H3v5",
  "zoom-in": "M14 11l4-4 4 4M18 16V7M2 16l4.039-9.69a.5.5 0 0 1 .923 0L11 16M3.304 13h6.392",
  "zoom-out": "M14 12l4 4 4-4M18 16V7M2 16l4.039-9.69a.5.5 0 0 1 .923 0L11 16M3.304 13h6.392",
  shortcuts: "M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3",
  mic: "M12 19v3M19 10v2a7 7 0 0 1-14 0v-2M12 2h0a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3h-0a3 3 0 0 1-3-3v-7a3 3 0 0 1 3-3z",
  clip: "M16 14v2.2l1.6 1M16 4h2a2 2 0 0 1 2 2v.832M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h2M10 16a6 6 0 1 0 12 0a6 6 0 1 0-12 0M9 2h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-6a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1z",
  snip: "M5.42 9.42 8 12M2 8a2 2 0 1 0 4 0a2 2 0 1 0-4 0M14 6l-8.58 8.58M2 16a2 2 0 1 0 4 0a2 2 0 1 0-4 0M10.8 14.8 14 18M16 12h-2M22 12h-2",
});

// The shortcuts of each page in the app's order, which the block shows in reading order between its Shortcuts key and its
// arrow.
const PAGED = [
  ["copy", "paste", "cut", "select-all", "undo", "redo", "copy-all", "cut-all", "delete-all", "find", "save", "print", "emoji"],
  [
    "switch-app", "show-desktop", "file-explorer", "lock-pc", "task-manager", "close-window", "new-tab", "close-tab", "reopen-tab", "refresh",
    "zoom-in", "zoom-out",
  ],
  Array.from({ length: 12 }, (_, n) => `F${n + 1}`),
];
const [COLUMNS, ROWS] = [3, 5];
// The box of the block's key in column `col` and row `row`, both from 0, if the block's corner stands at x, y.
const keyAt = ([x, y], col, row) => [x + col * 40.3, y + row * 31, 36.3, 27];

// The block from the corner `from` with the page `page` open. Gives the boxes of its keys by their names, and of each row
// without the two keys that stay.
function pageOpen(kit, from, page) {
  ground(kit);
  const [last, left] = [COLUMNS - 1, [...PAGED[page]]];
  const marks = { shortcuts: flatCap(kit, keyAt(from, last, 0), "shortcuts", true), next: flatCap(kit, keyAt(from, last, ROWS - 1)) };
  const [x, y, w, h] = marks.next;
  signAt(kit, "next", x + w / 2, y + 11, 13, kit.tones.ink);
  for (const n of PAGED.keys()) dot(kit, x + w / 2 + (n - 1) * 5, y + h - 5, n === page ? 1.6 : 1, n === page ? kit.tones.on : kit.tones.line);
  for (let row = 0; row < ROWS; row += 1) {
    const cells = [0, 1, 2].filter((col) => col < last || (row > 0 && row < ROWS - 1)).map((col) => keyAt(from, col, row)).slice(0, left.length);
    for (const cell of cells) {
      const name = left.shift();
      marks[name] = flatCap(kit, cell, SIGNS[name] ? name : null);
      if (!SIGNS[name]) sayAt(kit, name, cell[0] + cell[2] / 2, cell[1] + cell[3] / 2, "center");
    }
    marks[`row${row + 1}`] = [cells[0][0], cells[0][1], cells.at(-1)[0] + 36.3 - cells[0][0], 27];
  }
  return marks;
}

// The parts of `marks` named, for a picture that needs no others.
const only = (marks, ...names) => Object.fromEntries(names.map((name) => [name, marks[name]]));
const [NEAR, ROW_EDGE] = [1.523, 4];
const pagePicture = (page, more = () => ({})) => ({ size: [200, 252], by: NEAR, draw: (kit) => {
  const marks = pageOpen(kit, [7, 7], page);
  return { ...only(marks, "shortcuts", "next"), ...more(marks) };
} });
// One row of the block from edge to edge, as the book sets the names of each row level with it.
const rowPictures = (page) => Object.fromEntries(Array.from({ length: ROWS }, (_, row) => [`shortcuts-page-${page + 1}-row-${row + 1}`, { size: [200, 53], by: NEAR, draw: (kit) => {
  const marks = pageOpen(kit, [7, ROW_EDGE - keyAt([0, 0], 0, row)[1]], page);
  return { row: marks[`row${row + 1}`] };
} }]));
// Two of its keys from near, with the pointer on the key `on`.
const nearPicture = (from, page, on, ...named) => ({ size: [176, 104], by: 1.692, draw: (kit) => {
  const marks = pageOpen(kit, from, page);
  arrow(kit, marks[on][0] + 24, marks[on][1] + 18);
  return only(marks, ...named);
} });

// A row that opens a page of its own.
function opener(kit, end, y) {
  const { wide, high, tones } = kit;
  signAt(kit, "next", end - 8, y, 16, tones.ink);
  arrow(kit, wide / 2, y);
  return { from: end - 30, marks: { row: [1, 1, wide - 2, high - 2] } };
}

Object.assign(PICTURES, {
  "shortcuts-keyboard": { size: [368, 117], by: 1, each: true, draw: (kit) => {
    const { pen, tones } = kit;
    const { side } = PICTURES["mouse-keyboard"].draw(kit);
    for (const fill of [tones.paper, tones.soft]) {
      pen.fillStyle = fill;
      pen.fillRect(side[0], side[1], side[2], side[3]);
    }
    const cells = Array.from({ length: 15 }, (_, n) => [292.5 + (n % 3) * 21.5, 23 + Math.floor(n / 3) * 16.4, 19, 14]);
    const [shortcuts, next] = [cells[2], cells[14]];
    const names = [...PAGED[0]];
    for (const cell of cells) flatCap(kit, cell, cell === shortcuts ? "shortcuts" : cell === next ? "next" : names.shift(), cell === shortcuts);
    return { shortcuts, side };
  } },
  "shortcuts-key": { size: [176, 104], by: 1.692, draw: (kit) => {
    ground(kit);
    const at = (col, row) => keyAt([-18.3, 5], col, row);
    scrollPad(kit, 20, 80.5, 39);
    flatCap(kit, at(0, 0), "rclick");
    flatCap(kit, at(1, 0), "grab");
    flatCap(kit, at(2, 1), "mic");
    const shortcuts = flatCap(kit, at(2, 0), "shortcuts");
    arrow(kit, shortcuts[0] + 24, shortcuts[1] + 18);
    return { shortcuts };
  } },
  "shortcuts-power-key": { size: [176, 104], by: 1.692, draw: (kit) => {
    ground(kit);
    const at = (col, row) => keyAt([-18.3, -99], col, row);
    scrollPad(kit, 20, -26, 39);
    flatCap(kit, at(2, 3), "snip");
    flatCap(kit, at(0, 4), "fill");
    flatCap(kit, at(1, 4), "settings");
    const power = flatCap(kit, at(2, 4), "power");
    arrow(kit, power[0] + 24, power[1] + 18);
    return { power };
  } },
  ...rowPictures(0),
  ...rowPictures(1),
  "shortcuts-page-1": pagePicture(0, ({ redo: key }) => ({ key })),
  "shortcuts-page-3": pagePicture(2, ({ F5: key }) => ({ key })),
  "shortcuts-next": nearPicture([-18.3, -99], 0, "next", "next"),
  "shortcuts-copy-key": nearPicture([22, 5], 0, "copy", "copy", "paste"),
  "shortcuts-switch-key": nearPicture([22, 5], 1, "switch-app", "switch-app"),
  "shortcuts-settings-arrange": rowOf("shortcuts-order", -1, opener),
  // Two rows of the shortcuts, three of them with their numbers, then the foot of the page.
  "shortcuts-arrange-tiles": { size: [368, 262], by: 0.836, each: true, draw: (kit) => {
    const { wide, tones } = kit;
    ground(kit);
    const [w, h, foot] = [(wide - 38) / 3, 117, 265];
    const boxes = ["redo", "copy-all", "cut-all", "find", "save", "print"].map((name, n) => {
      const box = [14 + (n % 3) * (w + 8), 13 + Math.floor(n / 3) * (h + 8), w, h];
      const number = ["copy-all", "save", "find"].indexOf(name) + 1;
      plainBox(kit, box, number > 0 ? tones.lit : tones.key);
      const ink = number > 0 ? tones.litInk : tones.ink;
      signAt(kit, name, box[0] + w / 2, box[1] + 48, 20, ink);
      bar(kit, box[0] + w / 2 - 24, box[1] + 74, 48);
      if (number > 0) {
        dot(kit, box[0] + 17, box[1] + 17, 11, tones.badge);
        sayAt(kit, String(number), box[0] + 17, box[1] + 18, "center", tones.litInk);
      }
      return box;
    });
    flatCap(kit, [60, foot, 46, 32], "back");
    bar(kit, 120, foot + 16, 30);
    flatCap(kit, [164, foot, 46, 32], "next");
    const save = flatCap(kit, [wide - 129, foot, 128, 32], null, true);
    bar(kit, save[0] + 20, foot + 16, 84);
    return { first: boxes[1], save };
  } },
});
