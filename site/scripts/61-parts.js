// How a page that is too long for a small window is cut: the browser lays its pieces out in columns as high as a page,
// and each page of the book takes as many of them as stand side by side on it.

// What is never cut: a lesson's words, a picture with its steps, a note, a row, a question.
const PIECES = [".flow > :is(h2, p:not(.folio), figure)", ".what", ".part", ".steps > ol > li", ".notes > p", "dl > div", ".asks > div", ".ways > li"].join(", ");

// How many pages are cut in one step while nobody waits for them.
const CUT_AT_ONCE = 4;

// The pieces of each page of `article` that takes several in the window `room`, each as [piece, part]; the contents are
// always two. The pages get the marks of the lamp first, as a step's number takes room in its line.
const partsOf = (article, { room, look, evening }) => kept(`parts ${article.id} ${room.shape} ${room.u}`, function* () {
  const contents = article.querySelector(".contents");
  const found = { contents: [...contents.children].map((one) => [one, one.matches("ol + ol") ? 1 : 0]) };
  const pages = room.single ? [...article.querySelectorAll(".flow")] : [];
  for (let now = false; pages.length > 0; now = yield) {
    // For somebody who waits all that are left are laid out together, which is quicker.
    const some = pages.splice(0, now ? pages.length : CUT_AT_ONCE);
    for (const page of some) dress(page, look, evening);
    laidOut(some, () => {
      for (const page of some) found[page.dataset.page] = cutPage(page, room.u, article.dir === "rtl");
    });
  }
  return found;
});

// What `run` reads of `pages` of one article, which are laid out for it without being seen. All are before the first is
// read, as each change costs the browser its work anew.
function laidOut(pages, run) {
  const was = pages.map((page) => page.hidden);
  const article = pages[0].closest("article");
  const unseen = article.matches(".now") ? pages : [article, ...pages];
  for (const page of pages) page.hidden = false;
  for (const one of unseen) one.classList.add("unseen");
  const found = run();
  for (const one of unseen) one.classList.remove("unseen");
  pages.forEach((page, n) => (page.hidden = was[n]));
  return found;
}

// How wide a column of a page is, in units.
function columnWide() {
  const { page, margins, columns: [count, gap] } = LOOK;
  return (page.wide - margins[0] - margins[1] - gap * (count - 1)) / count;
}

// The least that goes over to a page's last part, in units.
const GOES_OVER = 160;

// The `pieces` of a page of one column, where little that goes over takes pieces of the part before with it, as long as
// that keeps as much itself.
function evened(pieces, u) {
  const boxes = pieces.map(([piece]) => piece.getClientRects()[0]);
  const last = pieces[pieces.length - 1][1];
  const over = pieces.findIndex(([, part]) => part === last);
  const before = pieces.findIndex(([, part]) => part === last - 1);
  if (last === 0 || before < 0) return pieces;
  const high = (from, to) => (boxes[to].bottom - boxes[from].top) / u;
  const goes = high(over, pieces.length - 1);
  let from = over;
  while (from > before && goes + (from < over ? high(from, over - 1) : 0) < GOES_OVER) from -= 1;
  if (from === before || high(before, from - 1) < GOES_OVER) return pieces;
  return pieces.map(([piece, part], n) => [piece, n >= from ? last : part]);
}

// The pieces of one page with the part each falls on.
function cutPage(page, u, rtl) {
  const { margins, columns } = LOOK;
  const [count, gap] = columns;
  const pitch = (columnWide() + gap) * u;
  const start = (box) => (rtl ? -box.right : box.left);
  const from = start(page.getBoundingClientRect()) + margins[page.classList.contains("start") ? 1 : 0] * u;
  const pieces = [...page.querySelectorAll(PIECES)].map((piece) => [piece, Math.floor(Math.round((start(piece.getClientRects()[0]) - from) / pitch) / count)]);
  return count === 1 ? evened(pieces, u) : pieces;
}

// How many pages of the book each page takes.
const countParts = (parts) => Object.fromEntries(Object.entries(parts).map(([name, pieces]) => [name, 1 + Math.max(0, ...pieces.map(([, part]) => part))]));
