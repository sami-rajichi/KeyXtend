// The field that finds words in the book.

// Types `text` into the field, as a hand does.
function type(text) {
  const { input } = Book.reading;
  input.focus();
  input.value = text;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}
const told = () => Book.reading.told.textContent;
const hrefs = (links) => links.map((link) => link.getAttribute("href"));
const lessonWays = (nav) => hrefs(ways(nav).filter((link) => link.closest(".pages")));
const yellowIn = (name) => [...(CSS.highlights.get(name) ?? [])];
const yellowWords = ({ startContainer, startOffset, endOffset }) => startContainer.data.slice(startOffset, endOffset);
const foundMarks = () => yellowIn("found").map(yellowWords);
const tally = (n) => `${Book.reading.find.dataset.count} ${n}`;

test("a letter is found with or without its capital, its accents and its Arabic marks", ["wide"], () => {
  const alike = {
    "Écran d’Été": "ecran d'ete", "ŒUVRE ça": "oeuvre ca", "Right\u00a0Click": "right click", "clé\u202f!": "cle !",
    "أإآٱا": "ااااا", "الأيْمَن": "الايمن", "لُغَةٌ": "لغه", "إلى": "الي", "مســـح": "مسح", "e\u0301a": "ea",
  };
  for (const [text, wanted] of Object.entries(alike)) same(asTyped(text).letters, wanted, text);
  // Each letter knows where it comes from, so that a mark covers the whole word.
  same(asTyped("مُسْح").from, [0, 2, 4]);
  same(asTyped("œx").from, [0, 0, 1]);
});

test("the marks at the edges of what one types count for nothing, but for those of a key", ["wide"], () => {
  const words = {
    "copy?": ["copy"], "How do I copy a text?!": ["how", "do", "i", "copy", "a", "text"], "(copy) [text] “word”, \"here\".": ["copy", "text", "word", "here"],
    "copier ?": ["copier"], "« copier » ; l’écran :": ["copier", "l'ecran"], "نسخ؟": ["نسخ"], "«نسخ» ، النص؛": ["نسخ", "النص"], "copy…": ["copy"],
    "Ctrl+C": ["ctrl+c"], "ctrl+c.": ["ctrl+c"], "Shift+?": ["shift+?"], "right-click": ["right-click"], "1.5": ["1.5"], "?": ["?"], "": [], " ": [],
  };
  for (const [text, wanted] of Object.entries(words)) same(typedWords(text), wanted, text);
  same(asTyped("٢٠٢٢").letters, "2022", "Arabic numbers");
});

// What one types, and a page that must be found by it.
const ASKED = {
  en: { "right click": "mouse-menu", "CLICK RIGHT": "mouse-menu", "menu right-cl": "mouse-menu" },
  fr: { "clic droit": "mouse-menu", "DEPLACER": "mouse-grab", "déplacer cliquant": "mouse-grab" },
  ar: { "الايمن": "mouse-menu", "الأيمن النقر": "mouse-menu", "الحَلْقة": "mouse-menu" },
};

test("the field finds the pages that hold all the words, tells how many, and marks the words", ownRooms(READER, BOTH), async () => {
  for (const lang of Book.langs) {
    const { nav, article } = await readingAt(`#${lang}`);
    if (!isSeen(nav)) Book.reading.list(true);
    for (const [text, page] of Object.entries(ASKED[lang])) {
      type(text);
      const words = asTyped(text).letters.split(" ");
      const cards = cardsOf(article).filter(({ list }) => !list);
      const holding = cards.filter(({ parts }) => {
        const all = parts.map((part) => textsOf(part).map(({ letters }) => letters).join("\n")).join("\n");
        return words.every((word) => all.includes(word));
      }).map(({ name }) => name);
      const { found } = Book.reading.outline;
      same(found.map(({ name }) => name), holding, `${lang}, “${text}”: the pages`);
      holds(holding.includes(page) && holding.length < cards.length / 2, `${lang}, “${text}”: ${holding.length} pages`);
      same(told(), tally(holding.length), `${lang}, “${text}”: what is told`);
      const marks = foundMarks();
      holds(marks.length > 0 && marks.every((mark) => words.includes(asTyped(mark).letters)), `${lang}, “${text}”: ${marks.filter((mark) => !words.includes(asTyped(mark).letters))} is marked`);
      const chapters = [...new Set(found.map(({ chapter }) => chapter))];
      same(hrefs(ways(nav)).filter((href) => chapters.includes(href.slice(4))).length, chapters.length, `${lang}, “${text}”: the chapters`);
      const shown = lessonWays(nav);
      holds(shown.length > 0 && shown.every((href) => holding.includes(href.slice(4))), `${lang}, “${text}”: ${shown}`);
      holds(shown.includes(`#${lang}-${page}`) || !Book.reading.best.title.includes(text), `${lang}, “${text}”: its own page is not shown`);
    }
  }
});

test("a chapter's name shows its found pages, and a found page brings the reader there", ownRooms(READER, ["wide"]), async () => {
  const { nav } = await readingAt("#en-title");
  type("click");
  const { found } = Book.reading.outline;
  same(openChapters(nav).length, 1, "the open chapters, as there are too many for all");
  chapterWay(nav, "copies").click();
  await followed();
  same(openChapters(nav), ["#en-copies"], "the chapter that is open");
  same(lessonWays(nav), found.filter(({ chapter, name }) => chapter === "copies" && name !== chapter).map(({ name }) => `#en-${name}`), "its found pages");
  const [link] = ways(nav).filter((one) => one.closest(".pages"));
  link.click();
  await followed();
  same([location.hash, here(nav)[1], told()], [link.getAttribute("href"), link.getAttribute("href"), tally(found.length)], "after a click on a found page");
  history.replaceState(null, "", location.pathname);
});

test("a chapter that was found is one click away, also from inside it and by Enter", ownRooms(READER, EVERY), async () => {
  const beside = innerWidth >= 960;
  const at = async (from, text) => {
    const { nav } = await readingAt(from);
    if (!isSeen(nav)) Book.reading.list(true);
    type(text);
    return nav;
  };
  // Only the chapter's own words hold this one.
  const alone = await at("#fr-mouse-menu", "deposer");
  same(Book.reading.outline.found.map(({ name }) => name), ["mouse"], "what was found");
  chapterWay(alone, "mouse").click();
  await followed();
  same([location.hash, here(alone), isSeen(alone)], ["#fr-mouse", ["#fr-mouse"], beside], "a chapter without a page under it");
  for (const from of ["#en-mouse-menu", "#en-voice"]) {
    const nav = await at(from, "mouse");
    const [before, open] = [lessonWays(nav), openChapters(nav)];
    holds(before.length > 0 && open.includes("#en-mouse") && Book.reading.best.name === "mouse", "its pages are not shown");
    pressKey("Enter", Book.reading.input);
    await followed();
    same([location.hash, openChapters(nav), isSeen(nav)], ["#en-mouse", open, beside], `Enter, from ${from}`);
    Book.reading.list(!beside);
    same(lessonWays(nav), before, `its found pages after Enter, from ${from}`);
  }
  // One that only holds what was found shows it first, and the next click goes there.
  const nav = await at("#en-title", "click");
  const { found } = Book.reading.outline;
  const holder = BOOK.chapters.map(([name]) => name).find((name) => !found.some((card) => card.name === name) && found.some(({ chapter }) => chapter === name) && !openChapters(nav).includes(`#en-${name}`));
  for (const stays of [true, beside]) {
    chapterWay(nav, holder).click();
    await followed();
    same([location.hash, openChapters(nav), isSeen(nav)], [`#en-${holder}`, [`#en-${holder}`], stays], `a click on ${holder}`);
  }
  history.replaceState(null, "", location.pathname);
});

// The ways of the outline that have a mark, each with its marked words.
function namedWays() {
  const marks = yellowIn("named").map((range) => [range.startContainer.parentElement.closest("a").getAttribute("href"), asTyped(yellowWords(range)).letters]);
  return Object.entries(Object.groupBy(marks, ([href]) => href)).map(([href, all]) => [href, all.map(([, words]) => words)]);
}

test("a name that holds all the words is marked in the outline, whose order stays", ownRooms(READER, BOTH), async () => {
  for (const lang of Book.langs) {
    const { nav } = await readingAt(`#${lang}-title`);
    const [[text, page]] = Object.entries(ASKED[lang]);
    if (!isSeen(nav)) Book.reading.list(true);
    type(text);
    const words = asTyped(text).letters.split(" ");
    const holding = () => ways(nav).filter((link) => words.every((word) => asTyped((link.querySelector("span") ?? link).textContent).letters.includes(word)));
    same(namedWays().map(([href]) => href), hrefs(holding()), `${lang}: the names with a mark`);
    const own = namedWays().find(([href]) => href === `#${lang}-${page}`);
    same(own?.[1].toSorted(), words.toSorted(), `${lang}: what is marked in the page's name`);
    const chapters = hrefs(ways(nav)).filter((href) => BOOK.chapters.some(([name]) => href === `#${lang}-${name}`));
    same(chapters, BOOK.chapters.map(([name]) => `#${lang}-${name}`).filter((href) => chapters.includes(href)), `${lang}: the order`);
    // Another chapter's names are marked when they come.
    const folded = ways(nav).filter((link) => link.getAttribute("aria-expanded") === "false").at(-1);
    Book.reading.outline.turn(folded.getAttribute("href").slice(4));
    same(namedWays().map(([href]) => href), hrefs(holding()), `${lang}: after another chapter`);
    type("");
    same(namedWays(), [], `${lang}: after the field is empty`);
  }
});

test("nothing found is told in a sentence, and the cross empties the field and brings all back", ownRooms(READER, ["wide"]), async () => {
  for (const lang of Book.langs) {
    const { nav } = await readingAt(`#${lang}-mouse-menu`);
    const { empty, find, input } = Book.reading;
    const before = hrefs(ways(nav));
    same([told(), isSeen(empty)], ["", false], "before");
    type("qzxj");
    same([told(), ways(nav).length, foundMarks().length, isSeen(empty)], [find.dataset.none, 0, 0, true], "nothing found");
    clickPlain(empty);
    same([input.value, told(), hrefs(ways(nav)), document.activeElement === input, isSeen(empty)], ["", "", before, true, false], "emptied");
    type({ en: "copy", fr: "copier", ar: "نسخ" }[lang]);
    const [all, marks] = [told(), foundMarks()];
    for (const text of { en: ["copy?", "(copy)"], fr: ["copier ?", "« copier »"], ar: ["نسخ؟", "«نسخ»"] }[lang]) {
      type(text);
      same([told(), foundMarks()], [all, marks], `“${text}”`);
    }
    type("   ");
    same([told(), hrefs(ways(nav))], ["", before], "blanks");
  }
});

test("the arrow keys and Enter work in the field and in what it found, and Escape empties it first", ownRooms(READER, ["wide"]), async () => {
  const { nav } = await readingAt("#fr-title");
  const { input } = Book.reading;
  type("clic droit");
  const all = ways(nav);
  pressKey("ArrowDown", input);
  same(document.activeElement, all[0], "down from the field");
  pressKey("ArrowDown", all[0]);
  pressKey("ArrowUp", all[1]);
  pressKey("ArrowUp", all[0]);
  same(document.activeElement, input, "back in the field");
  // Enter takes the page that has the words in its name.
  pressKey("Enter", input);
  await followed();
  same(location.hash, "#fr-mouse-menu", "after Enter");
  pressKey("Escape", input);
  same([input.value, Book.plain], ["", true], "after Escape");
  pressKey("Escape");
  same(Book.plain, false, "after another one");
  history.replaceState(null, "", location.pathname);
});

test("the field has a name, and what it found is said to those who listen", ["wide"], async () => {
  for (const lang of Book.langs) {
    const { nav } = await readingAt(`#${lang}`);
    const { input, told: output, empty, find } = Book.reading;
    same([find.getAttribute("role"), input.type, input.getAttribute("aria-label"), output.localName], ["search", "search", input.placeholder, "output"], lang);
    holds(input.placeholder !== "" && empty.textContent !== "", `${lang}: the field or its cross has no name`);
    // What one types stays between the reader and the page.
    same([input.autocomplete, input.spellcheck], ["off", false], `${lang}: what the browser does with the words`);
    type("e");
    const numbers = [...nav.querySelectorAll(".many")];
    same(numbers.map((one) => [one.closest("a").getAttribute("aria-description"), one.getAttribute("aria-hidden")]), numbers.map((one) => [tally(one.textContent), "true"]), `${lang}: the numbers in the outline`);
  }
});

test("a browser that cannot mark words finds the pages all the same", ["wide"], async () => {
  const was = globalThis.Highlight;
  delete globalThis.Highlight;
  try {
    await asOlder(async () => {
      const { nav } = await readingAt("#en");
      type("right click");
      holds(told() === tally(Book.reading.outline.found.length) && lessonWays(nav).length > 0, "nothing is shown");
      Book.lift();
    });
  } finally {
    globalThis.Highlight = was;
  }
});

test("the browser's own search finds every word of the language one reads", ownRooms(READER, BOTH), async () => {
  const { pages } = await readingAt("#en");
  const texts = pages.filter((page) => page.dataset.page !== "contents").flatMap((page) => [...page.querySelectorAll("h2, h3, p, li, dt, dd")]);
  // A line for the readers of another system is none of this one's.
  const hidden = texts.filter((one) => !isSeen(one) && !one.closest(".tag, [data-own]"));
  same(hidden.map((one) => one.textContent.slice(0, 30)), [], "words it would not find");
});

test("the book has its list of chapters back as it was, whatever was looked for", ownRooms(READER, BOTH), async () => {
  const parts = () => [".bar", ".find", ".contents"].map((what) => document.querySelector(`#en > ${what}`).outerHTML.replace(/ (style|class|tabindex)="[^"]*"/g, ""));
  await opened({ at: "#en-contents" });
  const before = parts();
  clickOn("[data-key=plain]");
  type("click");
  Book.lift();
  same(parts(), before, "the parts of the page that both have");
  same([foundMarks().length + namedWays().length, document.querySelectorAll("#en .contents :is(.pages, .many)").length], [0, 0], "what is left of the search");
});
