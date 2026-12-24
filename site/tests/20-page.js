// The page as it stands in its window.

test("the page has every language's plain text", EVERY, () => {
  same([...document.querySelectorAll("body > article")].map((a) => a.id), ["en", "fr", "ar"]);
});

test("the desk is drawn in the whole window, and nothing scrolls", EVERY, async () => {
  await Book.ready;
  const desk = document.querySelector(".ground").getBoundingClientRect();
  same([desk.width, desk.height], [innerWidth, innerHeight]);
  const { scrollWidth, scrollHeight } = document.documentElement;
  same([scrollWidth <= innerWidth, scrollHeight <= innerHeight], [true, true]);
});

test("the contents name the sections in the pages' own order, in every language", ["wide"], () => {
  const names = BOOK.chapters.map(([first]) => first);
  same(Object.keys(BOOK.sections), names);
  same(BOOK.chapters.flat(), BOOK.pages.slice(BOOK.pages.indexOf("contents") + 1));
  holds(Object.values(BOOK.sections).every((kind) => kind), "a section's key has no kind");
  for (const article of document.querySelectorAll("body > article")) {
    const listed = [...article.querySelectorAll(".contents a")].map((link) => [link.getAttribute("href"), link.querySelector(".key").dataset.section]);
    same(listed, names.map((name) => [`#${article.lang}-${name}`, name]), article.lang);
    same([...article.querySelectorAll("[data-page]")].map((page) => page.dataset.page), BOOK.pages, article.lang);
  }
});
