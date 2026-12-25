// What a window leaves on the pages when another takes its place: nothing. Who turns a tablet, or makes the window smaller
// and wide again, has the same book as one who opened it there.

// The names of the app's pictures by their data.
const NAMES = new Map([...document.querySelectorAll("#shots > noscript")].map((kept) => [dataOf(kept), kept.id.replace("kept-", "")]));

// The drawing in whose place the script put `image`, made from another one.
const DRAWING = document.querySelector("body > article:not(.now) .shot > svg");
function drawingOf(image) {
  const drawing = DRAWING.cloneNode(true);
  for (const [name, value] of [["class", image.className], ["aria-label", image.alt]]) drawing.setAttribute(name, value);
  drawing.querySelector("use").setAttribute("href", `#${NAMES.get(image.src)}`);
  return drawing;
}

// The pages of `article` as they came. Those of the browser's own language may lie on the desk already, so what the book
// has done to them is undone.
function pagesAsCame(article) {
  const copy = article.cloneNode(true);
  for (const own of copy.querySelectorAll(".notches, .folio, .no, .step, .line, .key canvas")) own.remove();
  for (const page of [copy, ...copy.querySelectorAll("[data-page], [data-page] *")]) page.classList.remove("now", "start", "left", "spread", "off", "first");
  for (const image of copy.querySelectorAll(".shot > img")) image.replaceWith(drawingOf(image));
  return copy;
}
const UNREAD = [...document.querySelectorAll("body > article")].map(pagesAsCame);

// The windows a reader goes through, one after the other.
const sizeOf = (name) => [WINDOWS[name].wide, WINDOWS[name].high];
const JOURNEYS = {
  "a phone's window made wide": [sizeOf("phone"), sizeOf("wide")],
  "a phone turned and turned back": [sizeOf("phone"), sizeOf("low"), sizeOf("phone")],
  "a tablet turned and turned back": [[768, 1024], [1024, 768], [768, 1024]],
  "a window zoomed and zoomed back": [[1366, 650], [1093, 520], [1366, 650]],
};

// Takes the book away and lays out the pages as they came; gives their languages.
async function unread() {
  await Book.ready;
  Book.leave();
  for (const article of UNREAD) document.getElementById(article.id).replaceWith(article.cloneNode(true));
  emptyStock();
  return UNREAD.map(({ lang }) => lang);
}

// Opens a book at `at` in a window of this `size`, on unread pages.
async function openedIn(size, at) {
  await unread();
  await opened({ at, size });
}

// What a visit may leave: the page or the card had the focus, and the key says that its card is closed again.
const VISITED = ["tabindex", "aria-expanded"];

// All that is written on the page beside its pictures, once every page was made ready: every element with its names, its
// attributes, its style and its own words. A card's place is left out, as each opening sets it anew.
function written() {
  allReady();
  const plain = (one) => [...one.attributes].filter(({ name }) => !["class", "style", ...VISITED].includes(name)).map(({ name, value }) => `${name}=${value}`);
  const styled = (one) => (one.matches("[data-card]") ? [] : [...one.style].map((name) => `${name}: ${one.style.getPropertyValue(name)}`));
  const words = (one) => [...one.childNodes].filter((node) => node instanceof Text).map((node) => node.data.trim());
  return [...document.querySelectorAll("html, body, nav, nav *, .now, .now *")]
    .filter((one) => !one.matches("canvas"))
    .map((one) => [one.localName, ...[[...one.classList], plain(one), styled(one)].map((all) => all.sort().join(" ")), words(one).join("|")].join("; "));
}

// Fails unless each piece of the pages is seen at one place of the book, and heard there.
function seenOnce(where) {
  const { pages, places } = Book.reader.scene;
  const seen = new Map();
  places.forEach((_, n) => {
    pages.show([[n, "start"], [n, "end"]]);
    for (const piece of document.querySelectorAll(`.now :is(${PIECES})`)) {
      if (isSeen(piece) && !piece.closest("[aria-hidden=true], [inert]")) seen.set(piece, [...(seen.get(piece) ?? []), n]);
    }
  });
  for (const piece of document.querySelectorAll(`.now :is(${PIECES})`)) {
    same(seen.get(piece)?.length ?? 0, 1, `${where}: how often one sees “${piece.textContent.trim().slice(0, 40)}”`);
  }
}

// What in `where` bears a mark of the window its page was cut for.
const marked = (where) => [...document.querySelectorAll(`${where} :is(.off, .first)`)].map((one) => `${one.className}: ${one.textContent.trim().slice(0, 24)}`);

test("a phone's page left at its second part is whole in a wide window", ownRooms("windows", ["phone"]), async () => {
  const { rest } = await opened({ at: "#en-mouse-how" });
  pressKey("PageDown");
  rest();
  same([partAt(Book.reader.scene.places, Book.reader.machine.at), lying()], [1, ["mouse-how"]]);
  inWindow(...sizeOf("wide"), Book.fit);
  same(marked(".flow"), [], "what is still marked");
  seenOnce("wide");
  // The next window measures the pages after the last one has gone.
  inWindow(...sizeOf("phone"), Book.fit);
  seenOnce("the phone again");
  Book.leave();
  same(marked("body"), [], "what is marked without a book");
});

for (const [journey, [first, ...more]] of Object.entries(JOURNEYS)) {
  test(`${journey} shows the same book as one opened there`, ownRooms("windows", ["phone"]), async () => {
    for (const lang of Book.langs) {
      const at = `#${lang}-mouse-how`;
      const fresh = [];
      for (const size of more) {
        await openedIn(size, at);
        fresh.push({ parts: countParts(Book.reader.scene.parts), all: written() });
      }
      await openedIn(first, at);
      seenOnce(`${lang}, ${first}`);
      more.forEach((size, n) => {
        const where = `${lang}, ${size}`;
        for (const id of ["windows", "linux"]) Book.reader.scene.cards.turn(id);
        inWindow(...size, Book.fit);
        same(countParts(Book.reader.scene.parts), fresh[n].parts, `${where}: the parts`);
        const now = written();
        same(now.filter((one, k) => one !== fresh[n].all[k]).slice(0, 3), fresh[n].all.filter((one, k) => one !== now[k]).slice(0, 3), `${where}: what is written there`);
        seenOnce(where);
      });
    }
  });
}
