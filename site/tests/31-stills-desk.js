// The stills of the desk with its note and its keys: the closed book, a page in the middle, and the first page after the
// cover, in every window. The round arrow of a half is shown as under a pointer.
{
  const pointed = () => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(".keys > *::before, .keys > *::after { opacity: 1 !important; border-color: #fff !important; }");
    document.adoptedStyleSheets = [sheet];
  };
  const views = { closed: [closed], open: [openAt("mouse-menu"), pointed], title: [openAt("title")] };
  for (const [name, [view, then]] of Object.entries(views)) {
    for (const size of SIZES) {
      for (const lang of ["en", "fr", "ar"]) {
        addStills({
          [`desk-${name}-${size}-${lang}-day`]: [size, lang, false, view, then],
          [`desk-${name}-${size}-${lang}-evening`]: [size, lang, true, view, then],
        });
      }
    }
  }
}

// The card of Linux after a browser refused the copy.
async function refusedCopy() {
  const { cards } = Book.reader.scene;
  cards.turn("linux");
  CLIPS.refuse = true;
  await copyBy(cards.find("linux").querySelector("[data-do=copy]"), Book.reader.clock);
  CLIPS.refuse = false;
  cards.lay();
}

// The two cards in every window, language and lamp, and the files on the reading page.
for (const size of SIZES) {
  for (const lang of ["en", "fr", "ar"]) {
    for (const lamp of ["day", "evening"]) {
      const evening = lamp === "evening";
      for (const id of ["windows", "linux"]) {
        addStills({ [`get-${id}-${size}-${lang}-${lamp}`]: [size, lang, evening, closed, () => Book.reader.scene.cards.turn(id)] });
      }
      addStills({ [`get-refused-${size}-${lang}-${lamp}`]: [size, lang, evening, closed, refusedCopy] });
      addStills({ [`offer-${size}-${lang}-${lamp}`]: [size, lang, evening, closed, () => Book.read("start-download")] });
    }
  }
}
