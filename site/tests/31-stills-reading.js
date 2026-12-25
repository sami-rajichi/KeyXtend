// The stills of the reading page: its beginning, a lesson, a chapter's head, what was found, the outline over a small
// window, and the end, in every window, language and lamp.
{
  const ASKED = { en: "right click", fr: "clic droit", ar: "الزر الايمن" };
  const readAt = (name, then = () => {}) => [openAt("title"), () => {
    Book.read();
    Book.reading.go(name);
    then(Book.reading);
  }];
  const views = {
    top: readAt(null),
    lesson: readAt("mouse-menu"),
    chapter: readAt("words"),
    found: readAt("mouse-menu", (page) => page.ask(ASKED[page.article.lang])),
    outline: readAt("mouse-menu", (page) => page.list(true)),
    end: readAt(null, (page) => page.article.querySelector(".imprint").scrollIntoView({ block: "center" })),
  };
  for (const [name, [view, then]] of Object.entries(views)) {
    for (const size of SIZES) {
      for (const lang of ["en", "fr", "ar"]) {
        addStills({
          [`read-${name}-${size}-${lang}-day`]: [size, lang, false, view, then],
          [`read-${name}-${size}-${lang}-evening`]: [size, lang, true, view, then],
        });
      }
    }
  }
}
