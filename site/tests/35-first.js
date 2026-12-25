// A first visit: the browser reads a picture only a moment after it was made, so nothing may lie, be cut or be drawn by
// what it has read. The other tests have all pictures from the start; these take the reader's way.

const VISIT = "first";

// Lays out the pages as they came, with pictures this browser has never read: the same data under a new name. Gives the
// languages, and `broken` data in place of the pictures' own if there is any.
const READ = dataOf;
let visits = 0;
async function firstVisit(broken = null) {
  visits += 1;
  const name = `#${visits}`;
  dataOf = (kept) => (broken ?? READ(kept)) + name;
  return unread();
}

// How many pictures of the language at hand the browser has not read.
const notRead = () => [...document.querySelectorAll(".now .shot > img")].filter((image) => image.naturalWidth === 0).length;

// Where each page of the language `lang` is cut: the part that each of its pieces falls on.
const cutOf = (lang) => Object.entries(whole(partsOf(document.getElementById(lang), Book.reader.scene))).map(([name, pieces]) => `${name}: ${pieces.map(([, part]) => part)}`);

// What differs between two such lists.
const otherwise = (now, last) => now.filter((one, n) => one !== last[n]);

test("a page is cut the same whether its pictures are read or not", ownRooms(VISIT, ["phone", "low", "tiny"]), async () => {
  for (const lang of Book.langs) {
    await firstVisit();
    // The closed book makes no picture, so all are made and measured in one go here.
    await opened({ at: `#${lang}`, asCame: true });
    const early = cutOf(lang);
    holds(notRead() > 0, `${lang}: all pictures were read before`);
    await shotsReady();
    emptyStock();
    Book.change({});
    same([notRead(), otherwise(cutOf(lang), early)], [0, []], `${lang}: the pictures not read, and the pages cut otherwise`);
  }
});

test("a page is cut the same while another language is at hand", ownRooms(VISIT, ["phone", "low"]), async () => {
  const [first, ...more] = await firstVisit();
  const { clock } = await opened({ at: `#${first}-title`, live: true, asCame: true });
  await clock.calm();
  const early = more.map(cutOf);
  for (const [n, lang] of more.entries()) {
    emptyStock();
    Book.speak(lang);
    same(otherwise(cutOf(lang), early[n]), [], `${lang}: the pages cut otherwise`);
  }
});

// The pages with a piece that does not lie on their paper, at any place of the book.
function offPaper() {
  const { pages, places } = Book.reader.scene;
  const found = new Set();
  places.forEach((_, n) => {
    pages.show([[n, "start"], [n, "end"]]);
    for (const page of document.querySelectorAll(".now [data-page]:not([hidden])")) {
      const paper = page.getBoundingClientRect();
      const boxes = [...page.querySelectorAll(PIECES)].flatMap((piece) => [...piece.getClientRects()]).filter(({ width }) => width > 0);
      if (boxes.some((box) => !inBox(box, paper, 1))) found.add(page.dataset.page);
    }
  });
  Book.reader.settle();
  return [...found];
}

test("on a first visit every word lies on its paper, by each lamp and in each language", ownRooms(VISIT, SIZES), async () => {
  const langs = await firstVisit();
  const { clock } = await opened({ at: `#${langs[0]}-mouse-how`, live: true, asCame: true });
  for (const lang of langs) {
    Book.speak(lang);
    for (const lamp of ["one", "the other"]) {
      await clock.calm();
      same(offPaper(), [], `${lang}, by ${lamp} lamp: the pages with words beside their paper`);
      Book.lamp();
    }
  }
  same(Book.plain, false, "the plain text");
});

// What was read of a page to draw it: each thing with its place, in whole units.
const spots = (words) => words.map(({ words: said, picture, x, y, w = 0, h = 0 }) => [said ?? (picture ? "a picture" : "a box"), ...[x, y, w, h].map(Math.round)].join(" "));

test("leaves turned before their pictures are read have them later, and all in its place", ownRooms(VISIT, ["wide", "phone"]), async () => {
  for (const lang of Book.langs) {
    await firstVisit();
    const { clock } = await opened({ at: `#${lang}`, live: true, asCame: true });
    // All in one go, so that the browser has no moment to read anything.
    Book.reader.go("mouse-how");
    clock.tick(2 * TIMES.open);
    for (let n = 0; n < 3; n += 1) {
      pressKey("PageDown");
      clock.tick(120);
    }
    const { pages } = Book.reader.scene;
    const early = [...pages.words];
    same([Book.plain, notRead() > 0, early.length > 0], [false, true, true], `${lang}: the plain text, pictures not read, and pages drawn`);
    await clock.calm();
    await shotsReady();
    for (const [name, words] of early) {
      const [n, side] = name.split(" ");
      const now = spots(pages.read(Number(n), side));
      same(otherwise(spots(words), now), [], `${lang}, ${name}: what stands elsewhere`);
      same(words.length, now.length, `${lang}, ${name}: how much stands there`);
    }
    same(stale(), 0, `${lang}: the count of wrong points`);
  }
});

test("a picture that cannot be read leaves its place empty, and the book goes on", ownRooms(VISIT, ["wide", "phone"]), async () => {
  const [lang] = await firstVisit("data:image/png;base64,AAAA");
  const { clock, view } = await opened({ at: `#${lang}`, live: true, asCame: true });
  Book.reader.go("mouse-how");
  await clock.calm();
  for (let n = 0; n < 3; n += 1) {
    pressKey("PageDown");
    clock.tick(120);
  }
  await clock.calm();
  same([Book.plain, view().kind, notRead() > 0], [false, "open", true], "the plain text, the book, and pictures not read");
  // What comes after has its pictures again.
  await firstVisit();
});

test("a page has its pictures when those of the lamp at hand are read", ["wide-first"], async () => {
  await firstVisit();
  await opened({ at: "#en-mouse-how", asCame: true });
  const { pages, places } = Book.reader.scene;
  const { at } = Book.reader.machine;
  const page = pages.page("mouse-how");
  await null;
  const side = places[at].start.names.includes("mouse-how") ? "start" : "end";
  const [seen, hidden] = ["day", "evening"].map((lamp) => page.querySelector(`.shot > .${lamp}`));
  same([seen.complete, pages.there(at, side)], [true, true], "both read");
  // New ones that the browser has not read.
  const anew = (image) => image.replaceWith(Object.assign(image.cloneNode(), { src: `${image.src}0` }));
  anew(hidden);
  same(pages.there(at, side), true, "without the one for the other lamp");
  anew(seen);
  same(pages.there(at, side), false, "without the one for this lamp");
});
