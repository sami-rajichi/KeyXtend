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
