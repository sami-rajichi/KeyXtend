// The page as it is without the book: which language is at hand, and by which lamp.

// Whether the system wants the evening's look.
const SYSTEM_LAMP = matchMedia("(prefers-color-scheme: dark)");

// Marks the article whose language is at hand; paper gets that one alone.
function takeUp(article) {
  for (const one of document.querySelectorAll("body > article")) one.classList.toggle("now", one === article);
  for (const link of document.querySelectorAll("nav a[data-cap]")) {
    if (link.lang === article.lang) link.setAttribute("aria-current", "true");
    else link.removeAttribute("aria-current");
  }
}

// Gives the reading page the look of day or evening.
function lampOn(evening) {
  document.body.className = `reading plain ${evening ? "evening" : "day"}`;
  document.documentElement.style.colorScheme = evening ? "dark" : "light";
}

// Takes the book's own things off the page, and shows all its pages.
function plainPage(evening) {
  document.documentElement.removeAttribute("style");
  lampOn(evening);
  for (const part of document.querySelectorAll("[data-page], [data-card], .keys")) part.hidden = part.matches(".keys, [data-card]");
  for (const part of document.querySelectorAll("nav a[data-cap]")) part.removeAttribute("style");
}

// The page as it came, for the next book.
function barePage() {
  const { body, documentElement: root } = document;
  root.removeAttribute("style");
  root.dir = FIRST.dir;
  body.className = "reading";
}
