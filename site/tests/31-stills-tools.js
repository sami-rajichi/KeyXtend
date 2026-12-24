// The stills of the chapters Clipboard history, Quick-fill and Selected text: in a wide window each two pages that lie side
// by side, and on a phone the first part of each page.
{
  const pagesOf = (chapter) => [...document.querySelectorAll("#en [data-page]")].map((one) => one.dataset.page).filter((name) => name === chapter || name.startsWith(`${chapter}-`));
  const looks = [["wide", "day"], ["wide", "evening"], ["phone", "day"]];
  for (const chapter of ["copies", "selected", "fill"]) {
    for (const lang of ["en", "fr", "ar"]) {
      for (const [size, lamp] of looks) {
        const pages = pagesOf(chapter).filter((_, n) => size === "phone" || n % 2 === 0);
        addStills(Object.fromEntries(pages.map((page) => [`${size}-${page}-${lang}-${lamp}`, [size, lang, LAMPS[lamp], openAt(page)]])));
      }
    }
  }
}
