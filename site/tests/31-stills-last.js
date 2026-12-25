// The stills of the book's last chapters, Systems, When something goes wrong, and About: in a wide window each two pages
// that lie side by side, and on a phone, upright and lying, the first part of each page.
{
  const pagesOf = (chapter) => [...document.querySelectorAll("#en [data-page]")].map((one) => one.dataset.page).filter((name) => name === chapter || name.startsWith(`${chapter}-`));
  const looks = [["wide", "day"], ["wide", "evening"], ["phone", "day"], ["low", "day"]];
  for (const chapter of ["systems", "wrong", "about"]) {
    for (const lang of ["en", "fr", "ar"]) {
      for (const [size, lamp] of looks) {
        const pages = pagesOf(chapter).filter((_, n) => size !== "wide" || n % 2 === 0);
        addStills(Object.fromEntries(pages.map((page) => [`${size}-${page}-${lang}-${lamp}`, [size, lang, LAMPS[lamp], openAt(page)]])));
      }
    }
  }
}
