// The look of the reading page: the book's blue on its paper, by either lamp, and the same where no script runs.

const toRgb = (hex) => light(hex).map((v) => lights(v)).join(", ");
const tonesOf = (one, part = null) => {
  const look = getComputedStyle(one, part);
  return ["color", "backgroundColor", "borderTopColor", "borderBottomColor", "borderInlineEndColor"].map((name) => look[name]);
};

test("a chapter's colour is on its sign and on the thin edge of its cards, and nowhere else", ownRooms(READER, ["wide"]), async () => {
  for (const evening of [false, true]) {
    const { article, nav, pages } = await readingAt("#en-mouse-menu", { evening });
    type("click");
    const { look } = Book;
    // The kinds whose colour is not the page's own blue or yellow.
    const others = ["point", "keep"].map((kind) => `rgb(${toRgb(keyTone(kind, look, evening)[0])})`);
    const seen = [...article.querySelectorAll("*")].filter((one) => !one.closest(".key, img") && isSeen(one));
    const wrong = seen.filter((one) => [tonesOf(one), tonesOf(one, "::before"), tonesOf(one, "::after")].flat().some((tone) => others.includes(tone)));
    same(wrong.map((one) => one.outerHTML.slice(0, 80)), [], "what else has a chapter's colour");
    for (const key of nav.querySelectorAll(".key")) {
      const { section, kind } = key.dataset;
      const wanted = `rgb(${toRgb(keyTone(kind, look, evening)[0])})`;
      same(getComputedStyle(key).backgroundColor, wanted, `the sign of ${section}`);
      const card = pages.find((page) => page.matches(`.flow[data-page^="${section}-"]`));
      const { borderInlineStartColor: edge, borderInlineStartWidth: wide } = getComputedStyle(card);
      same([edge, parseFloat(wide) <= 3], [wanted, true], `the edge of the cards of ${section}`);
    }
  }
});

test("without a script the page has the same look, all three languages, and no key that does nothing", ownRooms(READER, BOTH), async () => {
  await readingAt("#en-mouse-menu", { evening: false });
  const card = document.querySelector("#en-mouse-menu");
  const lookOf = () => [card, card.querySelector("h2"), document.body, card.closest("article").querySelector(".bar")].map((one) => [...tonesOf(one), getComputedStyle(one).font, one.offsetWidth]);
  const before = lookOf();
  Book.reading.leave();
  barePage();
  const back = withoutScript();
  try {
    same(lookOf().map((one, n) => (n === 0 ? one.slice(1) : one)), before.map((one, n) => (n === 0 ? one.slice(1) : one)), "the look");
    same([...document.querySelectorAll("body > article")].filter(isSeen).map((one) => one.lang), Book.langs, "the languages");
    same([...document.querySelectorAll(".find, .bar > button, .here, .pages, .spot")].filter(isSeen).length, 0, "the count of what needs a script");
    same(document.documentElement.scrollWidth <= innerWidth, true, "nothing scrolls sideways");
    for (const lang of Book.langs) {
      const article = document.getElementById(lang);
      const offer = article.querySelector(".offer");
      same([[...offer.querySelectorAll("a, code")].every(isSeen), [...offer.querySelectorAll("button, [data-own]")].some(isSeen)], [true, false], `${lang}: the files`);
      const [nav, bar] = [".contents", ".bar"].map((what) => article.querySelector(what));
      same(ways(nav).map((link) => link.getAttribute("href")), BOOK.chapters.map(([name]) => `#${lang}-${name}`), `${lang}: the outline`);
      article.querySelector("[data-page=voice]").scrollIntoView();
      const [list, text] = [nav, article.querySelector("[data-page=voice]")].map(boxOf);
      same(Math.round(boxOf(bar).top), 0, `${lang}: the bar`);
      if (innerWidth < 960) holds(list.bottom < text.top, `${lang}: the outline is not before the text`);
      else holds(list.top >= 0 && list.bottom <= innerHeight && (lang === "ar" ? list.left >= text.right : list.right <= text.left), `${lang}: the outline is not beside the text`);
    }
  } finally {
    back();
    scrollTo(0, 0);
  }
});

test("each step has the number of its picture, also without the book's own numbers", ownRooms(READER, ["wide"]), async () => {
  const { article } = await readingAt("#en-mouse-menu");
  const [first] = article.querySelectorAll("#en-mouse-menu ol");
  same([getComputedStyle(first.firstElementChild, "::before").content, [...article.querySelectorAll(".step")].filter(isSeen).length], ["counter(list-item)", 0]);
  same([...article.querySelectorAll("#en-mouse-menu .spot")].map((spot) => [spot.textContent, isSeen(spot)]), [["1", true], ["2", true], ["3", true]], "the numbers on the pictures");
});
