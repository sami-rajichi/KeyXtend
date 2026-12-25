// The reading page behind the key Search: its bar, its outline, its cards, and the ways between them and the book.

const READER = "read";
// The windows with the outline beside the text, and those where it lies over it.
const BESIDE = ["wide", "big", "small", "zoomed", "laptop"];
const OVER = ["phone", "low", "tiny"];
const MOST_LETTERS = 80;

// The reading page as one gets it from the book that lies open at `at`.
async function readingAt(at, wishes) {
  const book = await opened({ at, ...wishes });
  clickOn("[data-key=plain]");
  const { article } = Book.reading;
  const pages = [...article.querySelectorAll("[data-page]")];
  Book.reading.dress(pages);
  return { ...book, article, nav: article.querySelector(".contents"), pages };
}

// Waits until the page has followed a jump.
const followed = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done))));
const boxOf = (one) => one.getBoundingClientRect();
// Clicks `one` where the reader's hand would find it.
function clickPlain(one) {
  const { left, top, width, height } = boxOf(one);
  const found = document.elementFromPoint(left + width / 2, top + height / 2)?.closest("a, button");
  holds(found === one, `${found?.outerHTML.slice(0, 80)} lies over ${one.outerHTML.slice(0, 80)}`);
  found.click();
}
const ways = (nav) => [...nav.querySelectorAll("a")].filter((link) => link.getClientRects().length > 0);
const here = (nav) => [...nav.querySelectorAll("[aria-current]")].map((link) => link.getAttribute("href"));
const openChapters = (nav) => [...nav.querySelectorAll("[aria-expanded=true]")].map((link) => link.getAttribute("href"));
const chapterWay = (nav, name) => nav.querySelector(`a[href$="-${name}"]`);

test("the reading page shows all pages of the language at hand and no other, from the title to the licences", ownRooms(READER, SIZES), async () => {
  for (const lang of Book.langs) {
    const { article, pages } = await readingAt(`#${lang}-words`);
    same([...document.querySelectorAll("body > article")].filter(isSeen).map((one) => one.lang), [lang], "the languages one sees");
    const asPage = innerWidth < 960 ? pages.filter((page) => page.dataset.page !== "contents") : pages;
    same(asPage.filter((page) => !isSeen(page)).map((page) => page.dataset.page), [], `${lang}: pages one cannot see`);
    const [imprint, title, , ...chapters] = pages;
    const tops = [title, ...chapters, imprint, article.querySelector(".notices")].map((one) => boxOf(one).top);
    holds(tops.every((top, n) => n === 0 || top > tops[n - 1]), `${lang}: something is out of its order`);
    holds(document.documentElement.scrollWidth <= innerWidth, `${lang}: the page scrolls sideways, ${document.documentElement.scrollWidth}`);
    for (const line of [title, ...chapters].flatMap((page) => linesIn(page, 1))) holds(line.left >= 0 && line.right <= innerWidth, `${lang}: “${line.words}” leaves the window`);
  }
});

test("a lesson is one card with its name on top, also where the book needs two pages", ownRooms(READER, ["wide", "phone"]), async () => {
  const { article, pages } = await readingAt("#en-mouse-menu");
  same(document.activeElement.dataset.page, "mouse-menu", "the page with the focus");
  const bar = boxOf(article.querySelector(".bar"));
  const { top } = boxOf(document.activeElement);
  holds(top >= bar.bottom && top < bar.bottom + 40, `the card begins at ${top}, the bar ends at ${bar.bottom}`);
  const more = pages.filter((page) => page.dataset.with);
  holds(more.length > 5, "no lesson takes two pages");
  for (const page of more) {
    const [before, after] = [page.previousElementSibling, page].map(boxOf);
    holds(after.top < before.bottom && after.top > before.bottom - 40, `${page.dataset.page}: there is a gap before its second part`);
  }
  const cards = pages.filter((page) => page.matches(".flow:not([data-with])"));
  for (const card of cards.slice(1)) holds(boxOf(card).top >= boxOf(card.previousElementSibling).bottom + 10, `${card.dataset.page} touches the card before`);
});

test("the outline begins well under the field, and under what is told there", ownRooms(READER, SIZES), async () => {
  for (const lang of Book.langs) {
    const { article, nav } = await readingAt(`#${lang}-title`);
    if (!isSeen(nav)) Book.reading.list(true);
    for (const text of ["", "e"]) {
      type(text);
      nav.scrollTop = 0;
      const [input, output] = ["input", "output"].map((what) => boxOf(article.querySelector(`.find > ${what}`)));
      const by = linesIn(ways(nav)[0], 1)[0].top - Math.max(input.bottom, output.bottom);
      holds(by >= 14 && by <= 30, `${lang}, “${text}”: ${by.toFixed(1)}`);
    }
    // No line of the text shows between the field and the list, and what is told stays in the field's box.
    for (const text of ["", "e", "qzxj"]) {
      type(text);
      const [box, output, list] = [article.querySelector(".find"), article.querySelector(".find > output"), nav].map(boxOf);
      holds(Math.abs(list.top - box.bottom) < 0.1 && output.bottom <= box.bottom, `${lang}, “${text}”: the field ends at ${box.bottom}, its words at ${output.bottom}, and the list begins at ${list.top}`);
    }
  }
});

test("the outline and the bar stay in view beside the text, on the side where one begins to read", ownRooms(READER, BESIDE), async () => {
  for (const lang of Book.langs) {
    const { article, nav } = await readingAt(`#${lang}-snip`);
    const [bar, find, list, text] = [".bar", ".find", ".contents", "[data-page=snip]"].map((what) => boxOf(article.querySelector(what)));
    same([bar.top, bar.width >= document.documentElement.clientWidth - 1], [0, true], `${lang}: the bar`);
    holds(find.top >= bar.bottom - 1 && list.top >= find.top + 44 && list.bottom <= innerHeight + 1, `${lang}: the outline goes from ${find.top} to ${list.bottom}`);
    holds(lang === "ar" ? list.left >= text.right : list.right <= text.left, `${lang}: the outline is on the wrong side`);
    same(isSeen(document.querySelector(".now [data-do=outline]")), false, "a key that is not needed");
    // Folded, all chapters are there at once in a window as high as a usual screen.
    Book.reading.outline.turn("snip");
    if (innerHeight >= 768) holds(nav.scrollHeight <= nav.clientHeight + 1, `${lang}: the chapters take ${nav.scrollHeight} of ${nav.clientHeight}`);
  }
});

test("a chapter's name brings the reader there and shows its pages, one chapter at a time", ownRooms(READER, ["wide", "big"]), async () => {
  for (const lang of ["en", "ar"]) {
    const { nav } = await readingAt(`#${lang}-mouse-menu`);
    same([openChapters(nav), here(nav)], [[`#${lang}-mouse`], [`#${lang}-mouse`, `#${lang}-mouse-menu`]], "at a lesson");
    for (const name of ["voice", "type"]) {
      chapterWay(nav, name).click();
      await followed();
      const at = `#${lang}-${name}`;
      same([location.hash, openChapters(nav), here(nav)], [at, [at], [at]], `after a click on ${name}`);
      const { top } = boxOf(document.querySelector(at));
      holds(top >= 52 && top < 100, `${name} is at ${top}`);
      const shown = ways(nav).map((link) => link.getAttribute("href")).filter((href) => href.startsWith(`${at}-`));
      const pages = BOOK.chapters.find(([first]) => first === name).map((page) => document.querySelector(`#${lang} [data-page="${page}"]`));
      same(shown, pages.slice(1).filter((page) => !page.dataset.with && !page.querySelector(".ways")).map((page) => `#${lang}-${page.dataset.page}`), `the pages of ${name}`);
      const [first, last, list] = [chapterWay(nav, name), chapterWay(nav, shown[shown.length - 1].slice(4)), nav].map(boxOf);
      // Of a long chapter one sees as many as there is room for.
      holds(first.top >= list.top - 1 && (last.bottom <= list.bottom + 1 || first.top <= list.top + 1), `${name}: its pages are not in view`);
    }
    // The name of the open chapter folds it, and leaves the reader where they are.
    const was = scrollY;
    chapterWay(nav, "type").click();
    await followed();
    same([openChapters(nav), scrollY], [[], was], "folded");
  }
  history.replaceState(null, "", location.pathname);
});

test("the outline marks what one reads while the page scrolls", ownRooms(READER, ["wide"]), async () => {
  const { nav, article } = await readingAt("#en-title");
  same(here(nav), [], "at the title");
  for (const name of ["type-letters", "copies-list", "about"]) {
    const page = article.querySelector(`[data-page="${name}"]`) ?? article.querySelector("[data-page^=type-][id]");
    page.scrollIntoView();
    await followed();
    const [chapter] = BOOK.chapters.find((names) => names.includes(page.dataset.page));
    const own = nav.querySelector(`a[href="#en-${page.dataset.page}"]`);
    same(here(nav), [`#en-${chapter}`, ...(own && page.dataset.page !== chapter ? [`#en-${page.dataset.page}`] : [])], page.dataset.page);
  }
});

// Whether `row` of the outline is seen in it, and the mark of the place one reads at.
const isIn = (nav, row) => boxOf(row).top >= boxOf(nav).top - 1 && boxOf(row).bottom <= boxOf(nav).bottom + 1;
const readingMark = (nav) => [...nav.querySelectorAll("[aria-current]")].at(-1);

test("the outline shows the place one reads once the field is emptied, and when it is laid over the text", ownRooms(READER, ["wide", ...OVER]), async () => {
  const { nav } = await readingAt("#en-title");
  const { cards, outline } = Book.reading;
  const beside = isSeen(nav);
  if (beside) nav.style.height = "400px";
  for (const card of cards.filter(({ list }) => !list)) {
    outline.at(card);
    if (beside) type("mouse");
    else Book.reading.list(true);
    if (beside) type("");
    holds(isIn(nav, readingMark(nav)), `the mark of ${card.name} is out of view`);
    if (!beside) Book.reading.list(false);
  }
  nav.style.height = "";
});

test("the outline keeps the place one reads in view, and moves no more than that takes", ownRooms(READER, BESIDE), async () => {
  const { article, nav } = await readingAt("#en-title");
  const { cards, outline } = Book.reading;
  const over = innerHeight - nav.clientHeight;
  const names = cards.filter(({ list }) => !list);
  // Also as high as the inside of a browser is on two common screens.
  for (const high of [innerHeight, 630, 730]) {
    nav.style.height = `${high - over}px`;
    for (const [n, card] of [...names, ...names.toReversed()].entries()) {
      const [chapter, top] = [outline.here?.chapter, nav.scrollTop];
      const row = card.chapter === chapter && nav.querySelector(`a[href="#en-${card.name}"]`);
      const seen = row && isIn(nav, row);
      outline.at(card);
      holds(isIn(nav, readingMark(nav)), `${high} high, step ${n}: the mark of ${card.name} is out of view`);
      if (seen) same(nav.scrollTop, top, `${high} high, step ${n}: the outline moved for ${card.name}, which was in view`);
    }
  }
  nav.style.height = "";
  holds(article.contains(nav), "the outline left its page");
});

// Does `run` while `nav` is what the reader pointed at last, with a pointer that `rests` or with a finger, whatever this
// computer has.
function pointedAt(nav, rests, run) {
  Object.defineProperty(RESTS, "matches", { configurable: true, value: rests });
  nav.matches = (what) => what === ":hover";
  try {
    run();
  } finally {
    delete RESTS.matches;
    delete nav.matches;
  }
}

test("the outline stays where it is under a pointer that rests, and goes on after a finger", ownRooms(READER, BESIDE), async () => {
  const { nav } = await readingAt("#en-title");
  const { cards, outline } = Book.reading;
  const names = cards.filter(({ list }) => !list);
  const long = names.filter(({ chapter }) => chapter === "mouse");
  nav.style.height = "150px";
  outline.at(long[1]);
  const { scrollTop } = nav;
  const follows = (card, when) => {
    outline.at(card);
    holds(isIn(nav, readingMark(nav)) && nav.scrollTop !== scrollTop, `the mark of ${card.name} is out of view ${when}`);
  };
  pointedAt(nav, true, () => {
    for (const card of [long.at(-1), names.at(-1)]) {
      outline.at(card);
      same(nav.scrollTop, scrollTop, "the outline under the pointer");
    }
  });
  follows(long.at(-1), "once the pointer has gone");
  outline.at(long[1]);
  pointedAt(nav, false, () => {
    for (const card of [long.at(-1), names.at(-1)]) follows(card, "after a finger");
  });
  nav.style.height = "";
});

test("each card leads to its page in the book, and the bar's key back to where one left it", ownRooms(READER, BOTH), async () => {
  const first = await readingAt("#fr-voice");
  const names = first.pages.filter((page) => !page.dataset.with).map((page) => page.dataset.page).slice(3);
  same([...first.article.querySelectorAll(".here")].map((way) => way.value), names, "the ways into the book");
  document.querySelector(".now > .bar [data-do=book]").click();
  same([lying().includes("voice"), Book.reader.wishes.lang, document.querySelectorAll(".here").length], [true, "fr", 0], "back at the page");
  for (const name of ["mouse-menu", "look", names[names.length - 1]]) {
    const { article, address } = await readingAt("#fr-voice");
    article.querySelector(`.here[value="${name}"]`).click();
    same([lying().includes(name), address.now, Book.plain], [true, `#fr-${name}`, false], name);
  }
});

// The letters on each line of `block`, whatever parts of it stand there.
function lettersOf(block) {
  const lines = new Map();
  for (const { words, bottom } of linesIn(block, 1)) {
    const at = [...lines.keys()].find((key) => Math.abs(key - bottom) < 8) ?? bottom;
    lines.set(at, `${lines.get(at) ?? ""}${words}`);
  }
  return [...lines.values()].map((line) => line.replace(/\p{M}/gu, "").trim());
}

test("one can go back to the book while the page still scrolls", ownRooms(READER, ["wide"]), async () => {
  const { article } = await readingAt("#en-mouse-menu");
  window.dispatchEvent(new Event("scroll"));
  article.querySelector(".here[value=voice]").click();
  await followed();
  same([Book.fault, Book.plain, lying().includes("voice")], [null, false, true], "a fault, the reading page, and the book at that page");
});

test("no line of the text is longer than one can follow", ownRooms(READER, ["wide", "big", "small"]), async () => {
  for (const lang of Book.langs) {
    const { article } = await readingAt(`#${lang}`);
    const lines = [...article.querySelectorAll(".opening .lead, .flow :is(p, li, dd)")].flatMap(lettersOf);
    same(lines.filter((line) => line.length > MOST_LETTERS), [], `${lang}: the lines of more than ${MOST_LETTERS} letters`);
  }
});

test("in a small window a key of the bar lays the outline over the text, and a page chosen there puts it away", ownRooms(READER, OVER), async () => {
  for (const lang of ["fr", "ar"]) {
    const { article, nav } = await readingAt(`#${lang}-mouse-menu`);
    const key = article.querySelector("[data-do=outline]");
    same([isSeen(key), isSeen(nav), key.getAttribute("aria-expanded")], [true, false, "false"], "before");
    clickPlain(key);
    const [bar, find, list] = [article.querySelector(".bar"), article.querySelector(".find"), nav].map(boxOf);
    same([isSeen(nav), key.getAttribute("aria-expanded"), Math.round(find.top - bar.bottom), Math.round(list.top - find.bottom), list.width], [true, "true", 0, 0, document.documentElement.clientWidth], "open");
    chapterWay(nav, "copies").click();
    await followed();
    same([isSeen(nav), openChapters(nav)], [true, [`#${lang}-copies`]], "a chapter");
    const page = ways(nav).find((link) => link.closest(".pages"));
    page.click();
    await followed();
    same([isSeen(nav), location.hash, here(nav).includes(page.getAttribute("href"))], [false, page.getAttribute("href"), true], "a page");
    clickPlain(key);
    pressKey("Escape");
    same([isSeen(nav), Book.plain], [false, true], "after Escape");
  }
  history.replaceState(null, "", location.pathname);
});

test("another language keeps the page one reads, with its own title and direction", ownRooms(READER, BOTH), async () => {
  const { address } = await readingAt("#en-mouse-menu");
  address.now = "#ar";
  Book.follow("#ar");
  same(address.now, "#ar-mouse-menu", "the address");
  const { documentElement: root } = document;
  same([Book.reading.article.lang, root.lang, root.dir, document.title], ["ar", "ar", "rtl", document.getElementById("ar").dataset.title], "Arabic");
  same([here(document.querySelector("#ar .contents")), document.querySelectorAll("#en .here, #en .pages").length], [["#ar-mouse", "#ar-mouse-menu"], 0], "the page");
  Book.follow("#fr-look");
  same([Book.reading.article.lang, root.dir, here(document.querySelector("#fr .contents"))], ["fr", "ltr", ["#fr-look"]], "French");
  same([...document.querySelectorAll("body > nav [aria-current]")].map((link) => link.lang), ["fr"], "the language that is on");
  address.now = "#fr-look";
  pressKey("Escape");
  same([lying().includes("look"), Book.reader.wishes.lang, root.dir], [true, "fr", "ltr"], "the book");
});

test("the words of a card can be marked and copied", ownRooms(READER, BOTH), async () => {
  const { article } = await readingAt("#en-mouse-menu");
  const texts = [...article.querySelectorAll("#en-mouse-menu :is(h2, p, li)")];
  for (const text of texts) {
    text.scrollIntoView({ block: "center" });
    const [{ words, left, top, bottom }] = linesIn(text, 1);
    holds(text.contains(document.elementFromPoint(left + 2, (top + bottom) / 2)), `something lies over “${words}”`);
    getSelection().selectAllChildren(text);
    same(getSelection().toString().trim(), text.innerText.trim(), "what is copied");
  }
  holds(texts.length > 4, `${texts.length} texts`);
  getSelection().removeAllRanges();
});

test("the reading page has the lamp of the book, and follows the system's where the book does", ownRooms(READER, BOTH), async () => {
  for (const evening of [false, true]) {
    await readingAt("#en-mouse-menu", { evening });
    const { classList } = document.body;
    const seen = () => [classList.contains("evening"), isSeen(document.querySelector("#en-mouse-menu .shot > .evening")), shine(groundOf(document.querySelector("#en-mouse-menu"))) < 0.2];
    same(seen(), Array(3).fill(evening), `evening ${evening}`);
    Book.own = false;
    Book.dusk(!evening);
    same(seen(), Array(3).fill(!evening), "after the system's lamp");
    Book.lift();
    same(Book.reader.wishes.evening, !evening, "the book's lamp");
  }
});
