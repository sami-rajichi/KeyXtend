// What stands on each page of the book, its number, its sections' colours, and the thumb notches seen from each place.

// The first language's pages; the others have the same.
const FIRST = document.querySelector("body > article");

const BOOK = {
  // The pages' names in their order: the imprint, the title, the contents, and then the chapters.
  pages: [...FIRST.querySelectorAll("[data-page]")].map((page) => page.dataset.page),
  // Each section's kind, which its key's colour shows: writing, pointing, keeping, seeing, or the book itself.
  sections: Object.fromEntries([...FIRST.querySelectorAll(".contents .key")].map(({ dataset }) => [dataset.section, dataset.kind])),
  // The pages of each chapter, its section's own first.
  chapters: [],
  // How many sections the longer of the contents' two pages names.
  rows: Math.max(...[...FIRST.querySelectorAll(".contents > ol")].map((list) => list.children.length)),
  // How deep a notch is cut for a section that is near, and for one that is a whole book away.
  depth: [0.05, 0.725],
  // A key printed on a page: its size in the contents, the room around it for its shadow, and its sign's size.
  key: { small: 38, room: 26, sign: 21 },
};

for (const name of BOOK.pages.slice(3)) {
  if (name in BOOK.sections) BOOK.chapters.push([]);
  BOOK.chapters[BOOK.chapters.length - 1].push(name);
}

// A side of the open book: the names of its pages, and which `part` it is of a page that takes several; none for a page
// that is whole.
const sideOf = (names, part = null) => ({ names, part });
const EMPTY = sideOf([]);

// The places the book can lie open at, from the endpapers on. In a narrow window a place is one page, the imprint shares
// the title's, and a page that is too long there takes as many as `parts` says.
function placesOf(single, parts = {}) {
  const [imprint, title, contents] = BOOK.pages;
  if (single) {
    const cut = BOOK.chapters.flat().flatMap((name) => Array.from({ length: parts[name] ?? 1 }, (_, n) => sideOf([name], parts[name] > 1 ? n : null)));
    return [EMPTY, sideOf([imprint, title]), sideOf([contents], 0), sideOf([contents], 1), ...cut].map((end) => ({ start: EMPTY, end }));
  }
  const sides = [EMPTY, EMPTY, sideOf([imprint]), sideOf([title]), sideOf([contents], 0), sideOf([contents], 1)];
  for (const pages of BOOK.chapters) {
    // A chapter of several pages begins on the start side, even if the one before stays empty.
    if (pages.length > 1 && sides.length % 2 === 1) sides.push(EMPTY);
    sides.push(...pages.map((name) => sideOf([name])));
  }
  if (sides.length % 2 === 1) sides.push(EMPTY);
  return Array.from({ length: sides.length / 2 }, (_, n) => ({ start: sides[2 * n], end: sides[2 * n + 1] }));
}

// The place where the page `name` is, or its `part`; the endpapers where there is none of that name.
function placeOf(places, name, part = 0) {
  const all = places.flatMap((place, n) => ([place.start, place.end].some(({ names }) => names.includes(name)) ? [n] : []));
  return all[Math.min(part, all.length - 1)] ?? 0;
}

// The name of the first page at place `n` that says what it is, which the imprint does not; the endpapers have none.
const nameAt = (places, n) => [...places[n].start.names, ...places[n].end.names].find((name) => name !== BOOK.pages[0]);

// Which part of that page it is.
const partAt = (places, n) => (places[n].start.names.length > 0 ? places[n].start : places[n].end).part ?? 0;

// Whether two pages lie side by side.
const isWide = (places) => places[1].start.names.length > 0;

// The number of the page on a side of place `n`; the title page is page 1.
const numberAt = (places, n, on) => (isWide(places) ? 2 * (n - 1) + (on === "end" ? 1 : 0) : n);

// The number of the page `name`, or of its `part`.
function numberOf(places, name, part = 0) {
  const n = placeOf(places, name, part);
  return numberAt(places, n, places[n].start.names.includes(name) ? "start" : "end");
}

// The colours of a section's key, from the three keyboard themes.
function keyTone(kind, { native, et66, dolch }, evening) {
  const mode = evening ? "dark" : "light";
  const tones = {
    write: [native.light.enter, native.light.enterInk],
    point: [dolch[mode].enter, dolch[mode].enterInk],
    keep: [dolch[mode].danger, dolch[mode].dangerInk],
    see: [et66[mode].enter, et66[mode].enterInk],
    book: [dolch.light.keyMod, dolch.light.legendMod],
  };
  return tones[kind];
}

// The notches seen when the book lies open at place `n`: the next ones on the end side and those passed on the start side.
function cutsAt(places, n, look, evening) {
  const { row } = LOOK.notch;
  const ids = Object.keys(BOOK.sections);
  const cut = (id) => {
    const [face, ink] = keyTone(BOOK.sections[id], look, evening);
    const after = placeOf(places, id);
    const depth = mix(...BOOK.depth, Math.abs(after - n) / (places.length - 1));
    return { id, y: notchY(ids.indexOf(id)), after, depth, colour: light(face), ink: light(ink) };
  };
  return {
    // One page alone has no other side for the passed ones.
    start: isWide(places) ? ids.filter((id) => placeOf(places, id) < n).slice(-row).map(cut) : [],
    end: ids.filter((id) => placeOf(places, id) > n).slice(0, row).map(cut),
  };
}

// A blank key of a kind's colour as the pages show it, `wide` units across, in the light of its lamp.
const blankKey = (kind, look, wide, s, evening) => kept(`key ${kind} ${wide} ${s} ${evening}`, function* () {
  const [face] = keyTone(kind, look, evening);
  const { unit } = CAP;
  const lamp = evening ? LOOK.evening : LOOK.day;
  const skirt = hexOf(light(face).map((v) => v * 0.8));
  const f = capRelief({ w: unit, h: unit, face, skirt }, (s * wide) / unit, BOOK.key.room);
  yield;
  const shade = yield* shadow(f, lamp, { depth: 0.5 });
  const picture = yield* capPicture(f, lamp, () => 1);
  const canvas = canvasOf(picture.width, picture.height);
  const pen = canvas.getContext("2d");
  laySoft(pen, shade, 0, Math.round(capRise() * f.s));
  pen.drawImage(picture, 0, 0);
  return { canvas, s: f.s };
});

// Draws a section's key on its page's `canvas`.
function* printKey(canvas, id, look, wide, s, evening) {
  const kind = BOOK.sections[id];
  const blank = yield* blankKey(kind, look, wide, s, evening);
  const [, ink] = keyTone(kind, look, evening);
  const { room, sign } = BOOK.key;
  canvas.width = blank.canvas.width;
  canvas.height = blank.canvas.height;
  canvas.getContext("2d").drawImage(blank.canvas, 0, 0);
  const key = { w: CAP.unit, h: CAP.unit, ink, sign: { id, size: sign } };
  printCap(canvas, look, key, blank.s, { x: room, y: room + capRise() }, evening ? LOOK.evening : LOOK.day, 1);
}
